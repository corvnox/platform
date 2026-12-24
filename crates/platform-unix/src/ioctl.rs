// SPDX-License-Identifier: GPL-3.0-or-later

//! Thin `ioctl` and `fcntl` wrappers used by the Unix PTY backend.

use std::io;
use std::os::fd::RawFd;

use corvnox_pty::{PtyError, PtySize};

pub(crate) fn set_winsize(fd: RawFd, size: PtySize) -> Result<(), PtyError> {
    let winsize = libc::winsize {
        ws_row: size.rows,
        ws_col: size.cols,
        ws_xpixel: size.pixel_width,
        ws_ypixel: size.pixel_height,
    };
    loop {
        // SAFETY: `fd` is an open PTY descriptor owned by the caller for this
        // call, and `winsize` is a valid initialized pointer for `TIOCSWINSZ`.
        let result = unsafe { libc::ioctl(fd, libc::TIOCSWINSZ as _, &winsize) };
        if result >= 0 {
            return Ok(());
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(PtyError::io("ioctl TIOCSWINSZ", error));
        }
    }
}

pub(crate) fn set_cloexec(fd: RawFd) -> Result<(), PtyError> {
    let flags = get_fcntl(fd, libc::F_GETFD)?;
    set_fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC)
}

pub(crate) fn set_nonblocking(fd: RawFd) -> Result<(), PtyError> {
    let flags = get_fcntl(fd, libc::F_GETFL)?;
    set_fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK)
}

fn get_fcntl(fd: RawFd, command: libc::c_int) -> Result<libc::c_int, PtyError> {
    // SAFETY: `fd` is a live descriptor; `F_GETFD`/`F_GETFL` read descriptor
    // flags and the variadic ABI still expects an explicit third argument.
    let result = unsafe { libc::fcntl(fd, command, 0) };
    if result < 0 {
        return Err(PtyError::io("fcntl", io::Error::last_os_error()));
    }
    Ok(result)
}

fn set_fcntl(fd: RawFd, command: libc::c_int, value: libc::c_int) -> Result<(), PtyError> {
    // SAFETY: `fd` is a live descriptor; the integer flag argument matches the
    // descriptor flag commands used by this module.
    let result = unsafe { libc::fcntl(fd, command, value) };
    if result < 0 {
        return Err(PtyError::io("fcntl", io::Error::last_os_error()));
    }
    Ok(())
}
