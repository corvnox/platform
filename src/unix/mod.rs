// SPDX-License-Identifier: GPL-3.0-or-later

//! Unix PTY backend for Corvnox Terminal.
//!
//! This is the only module in `corvnox-platform` allowed to contain `unsafe`;
//! every block carries a `SAFETY` invariant. Portable contracts live in
//! `crate::pty`.

mod ioctl;
mod pty;
mod spawn;

pub use pty::UnixBackend;
