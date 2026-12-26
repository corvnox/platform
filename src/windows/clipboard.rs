// SPDX-License-Identifier: GPL-3.0-or-later

//! Planned Windows clipboard integration (skeleton; no implementation yet).
//!
//! Scope for a future implementation:
//!
//! - `CF_UNICODETEXT` read/write using `OpenClipboard`, `EmptyClipboard`,
//!   `GetClipboardData` and `SetClipboardData` with `GlobalAlloc`/
//!   `GMEM_MOVEABLE` buffers, converting between UTF-16 and Rust `String`.
//! - Retry/backoff when another process holds the clipboard open.
//! - Optional rich formats (HTML, RTF) through OLE data objects, and
//!   integration with the Win32 clipboard history where appropriate.
//! - No clipboard ownership leaks: memory ownership transfers to the system on
//!   `SetClipboardData`; failures free the global buffer before returning.
//!
//! No OS calls are made in the skeleton.
