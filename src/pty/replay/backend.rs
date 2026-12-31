// SPDX-License-Identifier: GPL-3.0-or-later

//! Scripted replay backend and capture API.

use std::sync::{Arc, Mutex};

use crate::pty::{ExitInfo, PtyBackend, PtyError, PtyHandle, PtySize, SpawnSpec};

use super::handle::ReplayHandle;
use super::state::{ReplayState, lock};

/// Scripted PTY backend with inspectable input/resize captures.
#[derive(Clone, Debug, Default)]
pub struct ReplayBackend {
    state: Arc<Mutex<ReplayState>>,
}

impl ReplayBackend {
    /// Creates an empty replay backend.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Queues one output chunk to be returned by subsequent reads.
    pub fn push_output(&self, bytes: impl Into<Vec<u8>>) {
        lock(&self.state).output.push_back(bytes.into());
    }

    /// Sets the exit state returned by `try_wait`/`wait`.
    pub fn finish(&self, exit: ExitInfo) {
        lock(&self.state).exit = Some(exit);
    }

    /// Returns all bytes written to the PTY so far.
    #[must_use]
    pub fn written(&self) -> Vec<u8> {
        lock(&self.state).written.clone()
    }

    /// Returns all resize requests in order.
    #[must_use]
    pub fn resizes(&self) -> Vec<PtySize> {
        lock(&self.state).resizes.clone()
    }

    /// Returns whether `kill` was requested.
    #[must_use]
    pub fn is_killed(&self) -> bool {
        lock(&self.state).killed
    }
}

impl PtyBackend for ReplayBackend {
    fn spawn(&self, _spec: &SpawnSpec) -> Result<Box<dyn PtyHandle>, PtyError> {
        Ok(Box::new(ReplayHandle {
            state: Arc::clone(&self.state),
        }))
    }
}
