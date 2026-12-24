// SPDX-License-Identifier: GPL-3.0-or-later

//! Unix PTY backend for Corvnox Terminal.
//!
//! This is the only platform crate allowed to contain `unsafe`; every block
//! carries a `SAFETY` invariant. The portable traits and session layer depend
//! on `corvnox-pty`, never on this crate.

#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

#[cfg(not(unix))]
compile_error!("corvnox-platform-unix supports Unix targets only");

mod ioctl;
mod pty;
mod spawn;

pub use pty::UnixBackend;
