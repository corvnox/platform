// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic in-memory PTY backend for session and replay tests.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};

use crate::{
    ExitInfo, PtyBackend, PtyError, PtyHandle, PtySize, ReadOutcome, SpawnSpec, WriteOutcome,
};

/// Shared in-memory script and capture for replay tests.
#[derive(Debug, Default)]
struct ReplayState {
    output: VecDeque<Vec<u8>>,
    written: Vec<u8>,
    resizes: Vec<PtySize>,
    exit: Option<ExitInfo>,
    killed: bool,
}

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

struct ReplayHandle {
    state: Arc<Mutex<ReplayState>>,
}

impl PtyHandle for ReplayHandle {
    fn read(&mut self, buf: &mut [u8]) -> Result<ReadOutcome, PtyError> {
        if buf.is_empty() {
            return Ok(ReadOutcome::Data(0));
        }
        let mut state = lock(&self.state);
        let mut count = 0;
        while count < buf.len() {
            let (taken, drained) = {
                let Some(front) = state.output.front() else {
                    break;
                };
                let taken = front.len().min(buf.len() - count);
                buf[count..count + taken].copy_from_slice(&front[..taken]);
                (taken, taken == front.len())
            };
            count += taken;
            if drained {
                state.output.pop_front();
            } else if let Some(front) = state.output.front_mut() {
                front.drain(..taken);
            }
        }
        if count == 0 {
            Ok(ReadOutcome::Eof)
        } else {
            Ok(ReadOutcome::Data(count))
        }
    }

    fn write(&mut self, bytes: &[u8]) -> Result<WriteOutcome, PtyError> {
        if bytes.is_empty() {
            return Ok(WriteOutcome::Written(0));
        }
        lock(&self.state).written.extend_from_slice(bytes);
        Ok(WriteOutcome::Written(bytes.len()))
    }

    fn resize(&mut self, size: PtySize) -> Result<(), PtyError> {
        lock(&self.state).resizes.push(size);
        Ok(())
    }

    fn try_wait(&mut self) -> Result<Option<ExitInfo>, PtyError> {
        Ok(lock(&self.state).exit)
    }

    fn wait(&mut self) -> Result<ExitInfo, PtyError> {
        lock(&self.state).exit.ok_or(PtyError::Closed)
    }

    fn kill(&mut self) -> Result<(), PtyError> {
        let mut state = lock(&self.state);
        state.killed = true;
        if state.exit.is_none() {
            state.exit = Some(ExitInfo::signaled(9));
        }
        Ok(())
    }
}

fn lock(state: &Mutex<ReplayState>) -> MutexGuard<'_, ReplayState> {
    match state.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
