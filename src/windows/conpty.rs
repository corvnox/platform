// SPDX-License-Identifier: GPL-3.0-or-later

//! Planned ConPTY backend (skeleton; no implementation yet).
//!
//! When implemented, this module will provide `WindowsBackend: PtyBackend` and
//! `ConPtyHandle: PtyHandle` using `CreatePseudoConsole`,
//! `ResizePseudoConsole`, `ClosePseudoConsole`, `CreateProcessW` with
//! `PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE`, anonymous pipes for stdout/stdin and
//! a Job Object for process-tree termination.
//!
//! Required invariants:
//!
//! - All handles are RAII-owned; `ClosePseudoConsole` and `CloseHandle` run on
//!   every exit path, including partial setup failure.
//! - Pipe handles used for the pseudoconsole are non-blocking (overlapped or
//!   reader-thread backed) so `read`/`write` never block the caller.
//! - `SpawnSpec` command line quoting, environment block construction and
//!   UTF-16 conversion are explicit and tested against the portable
//!   `corvnox_platform::pty` contracts.
//! - Every Win32 `unsafe` call carries a `SAFETY` comment; no `unsafe` leaves
//!   this module.
