// SPDX-License-Identifier: GPL-3.0-or-later

//! Planned macOS accessibility bridge (skeleton; no implementation yet).
//!
//! Scope for a future implementation:
//!
//! - Expose the pane/tab structure through `NSAccessibility`: roles, labels,
//!   values, focused element, selected tab and frame rectangles in screen
//!   coordinates.
//! - Post layout/focus/value-changed notifications when panes, tabs or
//!   terminal text change so VoiceOver follows the active session.
//! - Optional Assistive Technology permission checks
//!   (`AXIsProcessTrusted`) for features that inspect other applications;
//!   the terminal's own accessibility tree must work without that permission.
//!
//! No OS calls are made in the skeleton.
