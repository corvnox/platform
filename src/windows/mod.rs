// SPDX-License-Identifier: GPL-3.0-or-later

//! Windows platform backend skeleton for Corvnox Terminal.
//!
//! **Status: skeleton, not implemented.** Nothing in this module performs OS
//! calls, implements [`crate::pty::PtyBackend`], or is wired into `window`.
//! `lib.rs` enables this module only under `cfg(windows)`; Linux builds never
//! compile these files. The skeleton fixes the planned module layout and
//! records the contracts a real backend must satisfy.
//!
//! ## Planned layout
//!
//! - `conpty` — ConPTY pseudo-console backend implementing
//!   [`crate::pty::PtyBackend`] and [`crate::pty::PtyHandle`]. Owns all Win32
//!   `unsafe` for process, handle and pipe management, each block with a
//!   `SAFETY` invariant.
//! - `console` — Win32 console host integration: console modes, UTF-8 code
//!   page, VT input/output flags, `ReadConsoleInputW`/`WriteConsoleW` and
//!   legacy console fallback when ConPTY is unavailable.
//! - `ime` — input method integration: IMM32/TSF composition lifecycle,
//!   candidate-window placement and UTF-16 to UTF-8 commit conversion.
//! - `dpi` — per-monitor DPI awareness (PerMonitorV2), `WM_DPICHANGED`
//!   handling, logical/physical pixel conversion and cursor scaling.
//! - `clipboard` — Unicode and rich clipboard formats through the Win32
//!   clipboard or OLE data objects, including busy-clipboard retries.
//!
//! ## PTY contracts
//!
//! The portable contracts live in [`crate::pty`] and must not change for
//! Windows:
//!
//! - [`crate::pty::SpawnSpec`] maps to `CreateProcessW` with a quoted command
//!   line, optional working directory, explicit environment block when
//!   `clear_env` is set, and the pseudoconsole's inherited pipe handles.
//!   Initial [`crate::pty::PtySize`] maps to `COORD` columns/rows passed to
//!   `CreatePseudoConsole`.
//! - [`crate::pty::PtyHandle::read`] and
//!   [`crate::pty::PtyHandle::write`] must be non-blocking and report
//!   [`crate::pty::ReadOutcome::WouldBlock`] /
//!   [`crate::pty::WriteOutcome::WouldBlock`] instead of blocking when no
//!   data is ready.
//! - A closed pseudoconsole or exited child maps to
//!   [`crate::pty::ReadOutcome::Eof`] and [`crate::pty::PtyError::Closed`],
//!   mirroring the Unix `EIO` mapping.
//! - [`crate::pty::PtyHandle::resize`] maps to `ResizePseudoConsole`;
//!   `kill` terminates the child process tree (for example through a Job
//!   Object) and `try_wait`/`wait` report the process exit code in
//!   [`crate::pty::ExitInfo::code`] with `signal` always `None`.
//! - Dropping the handle closes the pseudoconsole, closes the pipe handles
//!   and reaps the child, matching the Unix RAII invariant.
//!
//! ## Safety
//!
//! The crate root denies `unsafe_code`. When a real backend replaces these
//! placeholders, `lib.rs` must attach `#[allow(unsafe_code)]` to this module
//! and every `unsafe` block must carry a `SAFETY` comment; the skeleton
//! itself contains no `unsafe` and no OS calls.

mod clipboard;
mod conpty;
mod console;
mod dpi;
mod ime;
