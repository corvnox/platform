// SPDX-License-Identifier: GPL-3.0-or-later

//! OS-neutral PTY contracts, spawn configuration and test backends.
//!
//! This module contains no OS calls and contains no `unsafe`. Backends such as
//! `crate::unix` implement these traits; session and tests depend on this
//! portable surface.

mod error;
mod null;
mod replay;
mod size;
mod spawn;
mod traits;

pub use error::PtyError;
pub use null::NullBackend;
pub use replay::ReplayBackend;
pub use size::PtySize;
pub use spawn::SpawnSpec;
pub use traits::{ExitInfo, PtyBackend, PtyHandle, ReadOutcome, WriteOutcome};
