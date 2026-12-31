// SPDX-License-Identifier: GPL-3.0-or-later

//! Real Unix PTY backend implementing the portable `corvnox-pty` traits.

mod backend;
mod handle;
mod process;
mod stream;

pub use backend::UnixBackend;
