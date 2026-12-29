// SPDX-License-Identifier: GPL-3.0-or-later

//! macOS platform backend for Corvnox Terminal.
//!
//! **Status: skeleton plus window-material contract.** `window_material`
//! defines the isolated adapter boundary for vibrancy/transparency but does
//! not perform Objective-C FFI yet and reports solid fallback for non-solid
//! requests. Nothing else performs OS calls or implements a new PTY backend.
//! `lib.rs` enables this module only under `cfg(target_os = "macos")`; Linux
//! builds never compile these files.
//!
//! `crate::unix` remains compiled on macOS and owns the current POSIX PTY
//! path (`posix_openpt`/`grantpt`/`unlockpt`/`ptsname_r`, `TIOCSWINSZ`,
//! `setsid`/`TIOCSCTTY`). The macOS module is where Darwin-specific PTY
//! behavior and native OS adapters land, keeping all macOS `unsafe` out of
//! portable code.
//!
//! ## Planned layout
//!
//! - `pty` — Darwin/BSD PTY backend or adapter: audit the Unix backend for
//!   macOS (`openpty`/`posix_openpt`, slave path lookup, `TIOCSWINSZ`,
//!   controlling-terminal setup, `EIO` on hangup) and decide whether
//!   `UnixBackend` is reused unchanged or wrapped. Must preserve every
//!   [`crate::pty`] contract and map child exit/signal status into
//!   [`crate::pty::ExitInfo`].
//! - `cocoa` — AppKit/Cocoa hooks that the `window` host needs: application
//!   activation policy, native menu bar, titlebar/traffic-light layout,
//!   fullscreen and window state restoration. The shared event loop and
//!   rendering stay in `window`; this module only exposes native adapters.
//! - `window_material` — vibrancy/transparency adapter contract for
//!   [`crate::window_material::WindowMaterial`]; the native
//!   `NSVisualEffectView`/`NSGlassEffectView` backend is pending and the
//!   adapter currently reports solid fallback without FFI.
//! - `ime` — input method integration through `NSTextInputClient`: marked
//!   text, candidate-window positioning, first-responder and input-context
//!   handling, and commit/preedit boundaries forwarded to the host.
//! - `clipboard` — `NSPasteboard` text and rich-format adapters, including
//!   `changeCount` filtering and pasteboard type negotiation.
//! - `accessibility` — `NSAccessibility` bridge: pane/tab roles, labels,
//!   focus and selection notifications, and permission checks for assistive
//!   clients.
//!
//! ## Contracts
//!
//! - Portable PTY contracts in [`crate::pty`] are unchanged on macOS:
//!   non-blocking reads/writes report `WouldBlock`, close/hangup maps to
//!   `Eof`/`PtyError::Closed`, resize maps to `TIOCSWINSZ`, and dropping a
//!   handle terminates and reaps the child process group.
//! - Native GUI adapters stay thin: they translate AppKit events into the
//!   winit/`window` host event flow instead of owning terminal state.
//! - Text crossing the boundary is UTF-8; AppKit `NSString`/UTF-16 values are
//!   converted at the adapter edge.
//!
//! ## Safety
//!
//! The crate root denies `unsafe_code`. When real backends replace these
//! placeholders, `lib.rs` must attach `#[allow(unsafe_code)]` to this module
//! and every `unsafe` block must carry a `SAFETY` comment; the current
//! skeleton and window-material contract contain no `unsafe` and no OS calls.

mod accessibility;
mod clipboard;
mod cocoa;
mod ime;
mod pty;
pub mod window_material;
