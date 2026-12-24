// SPDX-License-Identifier: GPL-3.0-or-later

//! PTY allocation and child process setup for Unix-like targets.

use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command};

use corvnox_pty::{PtyError, PtySize, SpawnSpec};

use crate::ioctl;

pub(crate) struct PtyPair {
    pub(crate) master: OwnedFd,
    pub(crate) slave: OwnedFd,
}

pub(crate) fn open_pty(size: PtySize) -> Result<PtyPair, PtyError> {
    // SAFETY: `posix_openpt` takes only flags and returns a fresh descriptor or
    // `-1`; it has no pointer arguments.
    let raw_master = unsafe { libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY) };
    if raw_master < 0 {
        return Err(PtyError::io("posix_openpt", io::Error::last_os_error()));
    }
    // SAFETY: `raw_master` is a fresh descriptor owned by this function.
    let master = unsafe { OwnedFd::from_raw_fd(raw_master) };
    ioctl::set_cloexec(master.as_raw_fd())?;

    // SAFETY: `master` is a live PTY master descriptor and both calls take no
    // pointer arguments.
    let grant = unsafe { libc::grantpt(master.as_raw_fd()) };
    if grant < 0 {
        return Err(PtyError::io("grantpt", io::Error::last_os_error()));
    }
    // SAFETY: as above; `unlockpt` only operates on the live PTY master.
    let unlock = unsafe { libc::unlockpt(master.as_raw_fd()) };
    if unlock < 0 {
        return Err(PtyError::io("unlockpt", io::Error::last_os_error()));
    }

    let slave = open_slave(master.as_raw_fd())?;
    ioctl::set_cloexec(slave.as_raw_fd())?;
    ioctl::set_winsize(slave.as_raw_fd(), size)?;
    ioctl::set_nonblocking(master.as_raw_fd())?;
    Ok(PtyPair { master, slave })
}

fn open_slave(master: RawFd) -> Result<OwnedFd, PtyError> {
    let mut name = [0 as libc::c_char; 256];
    // SAFETY: `name` is a writable buffer of `name.len()` bytes and `master`
    // is a live PTY master; `ptsname_r` writes at most the buffer length.
    let result = unsafe { libc::ptsname_r(master, name.as_mut_ptr(), name.len()) };
    if result != 0 {
        let source = io::Error::from_raw_os_error(result);
        return Err(PtyError::io("ptsname_r", source));
    }
    // SAFETY: `name` holds a NUL-terminated path produced by `ptsname_r` on
    // success; `open` only reads that path and takes flags.
    let raw_slave = unsafe {
        libc::open(
            name.as_ptr(),
            libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC,
        )
    };
    if raw_slave < 0 {
        return Err(PtyError::io("open PTY slave", io::Error::last_os_error()));
    }
    // SAFETY: `raw_slave` is a freshly opened descriptor owned here.
    Ok(unsafe { OwnedFd::from_raw_fd(raw_slave) })
}

pub(crate) fn spawn_child(spec: &SpawnSpec, slave_fd: RawFd) -> Result<Child, PtyError> {
    let mut command = Command::new(&spec.program);
    command.args(&spec.args);
    if let Some(cwd) = &spec.cwd {
        command.current_dir(cwd);
    }
    if spec.clear_env {
        command.env_clear();
    }
    for (key, value) in &spec.env {
        command.env(key, value);
    }

    // SAFETY: `pre_exec` runs `configure_child` in the forked child before
    // exec. The closure captures only a copyable file descriptor inherited by
    // the child, and performs async-signal-safe libc operations only.
    unsafe {
        command.pre_exec(move || configure_child(slave_fd));
    }
    command
        .spawn()
        .map_err(|error| PtyError::io("spawn process", error))
}

fn configure_child(slave_fd: RawFd) -> io::Result<()> {
    // SAFETY: called in the child before exec; `setsid` takes no arguments and
    // creates a new session/process group for the child.
    if unsafe { libc::setsid() } < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `slave_fd` is an inherited live PTY slave descriptor; attaching
    // it as the controlling terminal uses an explicit null pointer as the
    // variadic argument.
    let null = std::ptr::null::<libc::c_void>();
    if unsafe { libc::ioctl(slave_fd, libc::TIOCSCTTY as _, null) } < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `slave_fd` is valid and clearing close-on-exec keeps an inherited
    // standard stream usable if the slave landed on fd 0, 1, or 2.
    if unsafe { libc::fcntl(slave_fd, libc::F_SETFD, 0) } < 0 {
        return Err(io::Error::last_os_error());
    }
    for target in [libc::STDIN_FILENO, libc::STDOUT_FILENO, libc::STDERR_FILENO] {
        if slave_fd == target {
            continue;
        }
        // SAFETY: both descriptors are valid in the child; `dup2` duplicates
        // the slave onto the standard stream and clears close-on-exec there.
        if unsafe { libc::dup2(slave_fd, target) } < 0 {
            return Err(io::Error::last_os_error());
        }
    }
    if slave_fd > libc::STDERR_FILENO {
        // SAFETY: the extra slave descriptor is still owned by the child and
        // no longer needed after duplicating it onto 0/1/2.
        unsafe {
            libc::close(slave_fd);
        }
    }
    Ok(())
}
