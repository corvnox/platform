// SPDX-License-Identifier: GPL-3.0-or-later

//! Planned Darwin/BSD PTY backend (skeleton; no implementation yet).
//!
//! `crate::unix` currently provides the POSIX PTY implementation compiled on
//! macOS. This module will hold whatever Darwin-specific work is required:
//!
//! - Decide between reusing `UnixBackend` unchanged and adding a thin macOS
//!   backend built on `openpty`/`posix_openpt` with Darwin's slave-name
//!   handling.
//! - Map hangup/closed-slave errors (`EIO`) and child exit/signal status into
//!   the existing `corvnox_platform::pty` outcomes and `ExitInfo`.
//! - Keep `TIOCSWINSZ` sizing, controlling-terminal setup and process-group
//!   termination behaviorally identical to the Unix backend.
//!
//! No OS calls are made in the skeleton.
