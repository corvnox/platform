// SPDX-License-Identifier: GPL-3.0-or-later

//! Non-blocking PTY stream operations.

use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;

use crate::pty::{PtyError, PtySize, ReadOutcome, WriteOutcome};

use super::super::ioctl;
use super::handle::UnixPtyHandle;

impl UnixPtyHandle {
    pub(super) fn read_pty(&mut self, buf: &mut [u8]) -> Result<ReadOutcome, PtyError> {
        if buf.is_empty() {
            return Ok(ReadOutcome::Data(0));
        }
        loop {
            match self.master.read(buf) {
                Ok(0) => return Ok(ReadOutcome::Eof),
                Ok(count) => return Ok(ReadOutcome::Data(count)),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    return Ok(ReadOutcome::WouldBlock);
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) if error.raw_os_error() == Some(libc::EIO) => {
                    return Ok(ReadOutcome::Eof);
                }
                Err(error) => return Err(PtyError::io("read PTY", error)),
            }
        }
    }

    pub(super) fn write_pty(&mut self, bytes: &[u8]) -> Result<WriteOutcome, PtyError> {
        if bytes.is_empty() {
            return Ok(WriteOutcome::Written(0));
        }
        loop {
            match self.master.write(bytes) {
                Ok(0) => return Err(PtyError::Closed),
                Ok(count) => return Ok(WriteOutcome::Written(count)),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    return Ok(WriteOutcome::WouldBlock);
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error)
                    if error.kind() == io::ErrorKind::BrokenPipe
                        || error.raw_os_error() == Some(libc::EIO) =>
                {
                    return Err(PtyError::Closed);
                }
                Err(error) => return Err(PtyError::io("write PTY", error)),
            }
        }
    }

    pub(super) fn resize_pty(&mut self, size: PtySize) -> Result<(), PtyError> {
        ioctl::set_winsize(self.master.as_raw_fd(), size)
    }
}
