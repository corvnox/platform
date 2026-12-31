// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared PTY test support helpers.

mod handles;

pub use handles::{drain, read_until, write_all};
