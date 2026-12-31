// SPDX-License-Identifier: GPL-3.0-or-later

//! PTY allocation and child process setup for Unix-like targets.

mod child;
mod open;

pub(crate) use child::spawn_child;
pub(crate) use open::{PtyPair, open_pty};
