// SPDX-License-Identifier: GPL-3.0-or-later

//! Planned macOS clipboard integration (skeleton; no implementation yet).
//!
//! Scope for a future implementation:
//!
//! - `NSPasteboard` access for plain UTF-8 text (`public.utf8-plain-text`)
//!   and optional rich formats (HTML, RTF) with explicit type negotiation.
//! - `changeCount` tracking so paste operations ignore stale or self-written
//!   pasteboard contents.
//! - Selection clipboard (`NSPasteboardTypeFind`/`NSFindPboard`) is not part
//!   of the initial scope; the Linux PRIMARY/X11 selection behavior has no
//!   direct macOS equivalent and must be documented before adding one.
//!
//! No OS calls are made in the skeleton.
