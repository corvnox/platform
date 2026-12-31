// SPDX-License-Identifier: GPL-3.0-or-later

//! Unix PTY backend and spawn entry point.

use std::fs::File;
use std::os::fd::AsRawFd;

use crate::pty::{PtyBackend, PtyError, PtyHandle, SpawnSpec};

use super::super::spawn::{PtyPair, open_pty, spawn_child};
use super::handle::UnixPtyHandle;

/// Unix PTY backend: Linux/BSD PTY allocation with std process spawning.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct UnixBackend;

impl UnixBackend {
    /// Creates a Unix PTY backend.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl PtyBackend for UnixBackend {
    fn spawn(&self, spec: &SpawnSpec) -> Result<Box<dyn PtyHandle>, PtyError> {
        let pair = open_pty(spec.size)?;
        let child = spawn_child(spec, pair.slave.as_raw_fd())?;
        let PtyPair { master, slave } = pair;
        drop(slave);
        Ok(Box::new(UnixPtyHandle {
            master: File::from(master),
            child,
        }))
    }
}
