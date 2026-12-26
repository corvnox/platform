// SPDX-License-Identifier: GPL-3.0-or-later

//! Planned Win32 console integration (skeleton; no implementation yet).
//!
//! Scope for a future implementation:
//!
//! - Console modes and code page setup (`SetConsoleMode` with
//!   `ENABLE_VIRTUAL_TERMINAL_PROCESSING`, `SetConsoleCP`/`SetConsoleOutputCP`
//!   to UTF-8) for any direct console host path.
//! - VT input/output flags so legacy console hosts behave like the PTY path.
//! - `ReadConsoleInputW`/`WriteConsoleW` fallback for environments where
//!   ConPTY is unavailable, mapping input records into the same byte stream
//!   that `corvnox-platform` expects.
//! - Console resize and title state, converted to `PtySize` and portable
//!   session notifications.
//!
//! No OS calls are made in the skeleton.
