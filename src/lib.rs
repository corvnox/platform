// SPDX-License-Identifier: GPL-3.0-or-later

//! OS and PTY adapter layer for Corvnox Terminal.
//!
//! `pty` holds the OS-neutral contracts, spawn specification and test
//! backends; `unix` implements the real Unix PTY backend using `libc`.
//! `unsafe` is forbidden everywhere except the platform backend module, where
//! every block carries a `SAFETY` invariant.

#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

pub mod pty;

#[cfg(unix)]
#[allow(unsafe_code)]
pub mod unix;

#[cfg(windows)]
pub mod windows;

#[cfg(target_os = "macos")]
pub mod macos;

pub use pty::{
    ExitInfo, NullBackend, PtyBackend, PtyError, PtyHandle, PtySize, ReadOutcome, ReplayBackend,
    SpawnSpec, WriteOutcome,
};
#[cfg(unix)]
pub use unix::UnixBackend;
