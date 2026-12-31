// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic in-memory PTY backend for session and replay tests.

mod backend;
mod handle;
mod state;

pub use backend::ReplayBackend;
