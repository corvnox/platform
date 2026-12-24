// SPDX-License-Identifier: GPL-3.0-or-later

//! Null PTY backend for tests that only need an inert handle.

use super::{
    ExitInfo, PtyBackend, PtyError, PtyHandle, PtySize, ReadOutcome, SpawnSpec, WriteOutcome,
};

/// Backend whose handles discard writes, resize, and report EOF immediately.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct NullBackend;

impl NullBackend {
    /// Creates a null backend.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl PtyBackend for NullBackend {
    fn spawn(&self, _spec: &SpawnSpec) -> Result<Box<dyn PtyHandle>, PtyError> {
        Ok(Box::new(NullHandle))
    }
}

struct NullHandle;

impl PtyHandle for NullHandle {
    fn read(&mut self, buf: &mut [u8]) -> Result<ReadOutcome, PtyError> {
        if buf.is_empty() {
            return Ok(ReadOutcome::Data(0));
        }
        Ok(ReadOutcome::Eof)
    }

    fn write(&mut self, bytes: &[u8]) -> Result<WriteOutcome, PtyError> {
        Ok(WriteOutcome::Written(bytes.len()))
    }

    fn resize(&mut self, _size: PtySize) -> Result<(), PtyError> {
        Ok(())
    }

    fn try_wait(&mut self) -> Result<Option<ExitInfo>, PtyError> {
        Ok(Some(ExitInfo::exited(0)))
    }

    fn wait(&mut self) -> Result<ExitInfo, PtyError> {
        Ok(ExitInfo::exited(0))
    }

    fn kill(&mut self) -> Result<(), PtyError> {
        Ok(())
    }
}
