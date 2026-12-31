// SPDX-License-Identifier: GPL-3.0-or-later

//! Child process spawning and pre-exec configuration.

use std::io;
use std::os::fd::RawFd;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command};

use crate::pty::{PtyError, SpawnSpec};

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
