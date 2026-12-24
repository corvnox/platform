// SPDX-License-Identifier: GPL-3.0-or-later

//! Portable backend and handle contracts.

use super::{PtyError, PtySize, SpawnSpec};

/// Result of a non-blocking PTY read attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadOutcome {
    /// Number of bytes written into the caller buffer.
    Data(usize),
    /// No data is currently available.
    WouldBlock,
    /// The PTY peer closed or the child exited.
    Eof,
}

/// Result of a non-blocking PTY write attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteOutcome {
    /// Number of bytes accepted by the PTY.
    Written(usize),
    /// The PTY input buffer is full; retry later.
    WouldBlock,
}

/// Portable child exit information.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExitInfo {
    /// Exit status code, when the process exited normally.
    pub code: Option<i32>,
    /// Terminating signal number, when the process was signalled.
    pub signal: Option<i32>,
}

impl ExitInfo {
    /// Creates a normal exit result.
    #[must_use]
    pub const fn exited(code: i32) -> Self {
        Self {
            code: Some(code),
            signal: None,
        }
    }

    /// Creates a signal-terminated result.
    #[must_use]
    pub const fn signaled(signal: i32) -> Self {
        Self {
            code: None,
            signal: Some(signal),
        }
    }

    /// Returns `true` for a normal exit with status zero.
    #[must_use]
    pub fn success(&self) -> bool {
        self.code == Some(0) && self.signal.is_none()
    }
}

/// Factory for PTY-backed child processes.
pub trait PtyBackend: Send + Sync {
    /// Spawns a child process attached to a new PTY.
    fn spawn(&self, spec: &SpawnSpec) -> Result<Box<dyn PtyHandle>, PtyError>;
}

/// One live PTY master and its child process.
pub trait PtyHandle: Send {
    /// Attempts one non-blocking read.
    fn read(&mut self, buf: &mut [u8]) -> Result<ReadOutcome, PtyError>;
    /// Attempts one non-blocking write.
    fn write(&mut self, bytes: &[u8]) -> Result<WriteOutcome, PtyError>;
    /// Resizes the PTY window.
    fn resize(&mut self, size: PtySize) -> Result<(), PtyError>;
    /// Polls the child without blocking.
    fn try_wait(&mut self) -> Result<Option<ExitInfo>, PtyError>;
    /// Waits for the child to exit.
    fn wait(&mut self) -> Result<ExitInfo, PtyError>;
    /// Requests termination of the child.
    fn kill(&mut self) -> Result<(), PtyError>;
}
