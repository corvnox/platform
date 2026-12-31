// SPDX-License-Identifier: GPL-3.0-or-later

//! PTY pair allocation and slave opening.

use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};

use crate::pty::{PtyError, PtySize};

use super::super::ioctl;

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
