// SPDX-License-Identifier: GPL-3.0-or-later

//! OS-neutral PTY contracts, spawn configuration and test backends.
//!
//! This crate contains no OS calls and forbids `unsafe`. Platform crates such
//! as `corvnox-platform-unix` implement the traits; session and tests depend
//! only on this portable surface.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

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
