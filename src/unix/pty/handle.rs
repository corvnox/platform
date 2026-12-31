// SPDX-License-Identifier: GPL-3.0-or-later

//! Unix PTY handle and portable trait delegation.

use std::fs::File;
use std::process::Child;

use crate::pty::{ExitInfo, PtyError, PtyHandle, PtySize, ReadOutcome, WriteOutcome};

pub(super) struct UnixPtyHandle {
    pub(super) master: File,
    pub(super) child: Child,
}

impl PtyHandle for UnixPtyHandle {
    fn read(&mut self, buf: &mut [u8]) -> Result<ReadOutcome, PtyError> {
        self.read_pty(buf)
    }

    fn write(&mut self, bytes: &[u8]) -> Result<WriteOutcome, PtyError> {
        self.write_pty(bytes)
    }

    fn resize(&mut self, size: PtySize) -> Result<(), PtyError> {
        self.resize_pty(size)
    }

    fn try_wait(&mut self) -> Result<Option<ExitInfo>, PtyError> {
        self.try_wait_child()
    }

    fn wait(&mut self) -> Result<ExitInfo, PtyError> {
        self.wait_child()
    }

    fn kill(&mut self) -> Result<(), PtyError> {
        self.kill_child()
    }
}
