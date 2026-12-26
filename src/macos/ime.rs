// SPDX-License-Identifier: GPL-3.0-or-later

//! Planned macOS IME integration (skeleton; no implementation yet).
//!
//! Scope for a future implementation:
//!
//! - `NSTextInputClient` conformance: `setMarkedText`, `unmarkText`,
//!   `selectedRange`, `firstRectForCharacterRange`, `doCommandBySelector` and
//!   handling of the composed-string commit sequence.
//! - Candidate-window placement relative to the focused cursor cell in
//!   screen coordinates, including multi-monitor and backing-scale conversion.
//! - Routing preedit and committed UTF-8 text into the same host event path
//!   used by winit `WindowEvent::Ime`, preserving commit boundaries.
//! - Input-source changes (ABC, dead keys, CJK IMEs) without leaking marked
//!   text into the PTY.
//!
//! No OS calls are made in the skeleton.
