// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared replay state and lock helper.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard};

use crate::pty::{ExitInfo, PtySize};

/// Shared in-memory script and capture for replay tests.
#[derive(Debug, Default)]
pub(super) struct ReplayState {
    pub(super) output: VecDeque<Vec<u8>>,
    pub(super) written: Vec<u8>,
    pub(super) resizes: Vec<PtySize>,
    pub(super) exit: Option<ExitInfo>,
    pub(super) killed: bool,
}

pub(super) fn lock(state: &Mutex<ReplayState>) -> MutexGuard<'_, ReplayState> {
    match state.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}
