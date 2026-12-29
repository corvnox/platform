// SPDX-License-Identifier: GPL-3.0-or-later

//! Windows platform backend for Corvnox Terminal.
//!
//! **Status: partial.** `window_material` implements the DWM backdrop adapter
//! with isolated `dwmapi` FFI and `SAFETY` invariants. The remaining modules
//! are skeletons: nothing else performs OS calls or implements
//! [`crate::pty::PtyBackend`]. `lib.rs` enables this module only under
//! `cfg(windows)`; Linux builds never compile these files.
//!
//! ## Planned layout
//!
//! - `conpty` — ConPTY pseudo-console backend implementing
//!   [`crate::pty::PtyBackend`] and [`crate::pty::PtyHandle`]. Owns Win32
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
//! - `window_material` — DWM backdrop adapter for
//!   [`crate::window_material::WindowMaterial`] requests, with
//!   `DWMWA_SYSTEMBACKDROP_TYPE`, frame extension and optional immersive dark
//!   mode.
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
//! The crate root denies `unsafe_code` and `lib.rs` attaches
//! `#[allow(unsafe_code)]` to this module. Every `unsafe` block in
//! `window_material` carries a `SAFETY` comment; the remaining skeleton files
//! contain no `unsafe` and no OS calls.

mod clipboard;
mod conpty;
mod console;
mod dpi;
mod ime;
pub mod window_material;
