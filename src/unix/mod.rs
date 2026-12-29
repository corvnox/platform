// SPDX-License-Identifier: GPL-3.0-or-later

//! Unix platform backend for Corvnox Terminal.
//!
//! The Unix PTY backend owns the POSIX `unsafe` calls; every block carries a
//! `SAFETY` invariant. Portable contracts live in `crate::pty`. Linux
//! compositor detection and the no-op window-material adapter live in
//! `window_material` and contain no `unsafe`.

mod ioctl;
mod pty;
mod spawn;
#[cfg(not(target_os = "macos"))]
pub mod window_material;

pub use pty::UnixBackend;
