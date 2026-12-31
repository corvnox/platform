// SPDX-License-Identifier: GPL-3.0-or-later

//! Scripted replay handle.

use std::sync::{Arc, Mutex};

use crate::pty::{ExitInfo, PtyError, PtyHandle, PtySize, ReadOutcome, WriteOutcome};

use super::state::{ReplayState, lock};

pub(super) struct ReplayHandle {
    pub(super) state: Arc<Mutex<ReplayState>>,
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
