// SPDX-License-Identifier: GPL-3.0-or-later

//! Planned Windows IME integration (skeleton; no implementation yet).
//!
//! Scope for a future implementation:
//!
//! - IMM32 (`ImmGetContext`, `ImmSetCompositionWindow`,
//!   `ImmSetCandidateWindow`) or TSF composition lifecycle.
//! - Handling `WM_IME_STARTCOMPOSITION`, `WM_IME_COMPOSITION`,
//!   `WM_IME_CHAR` and `WM_IME_ENDCOMPOSITION`, preserving preedit text and
//!   commit boundaries for the `window` host.
//! - Candidate-window placement relative to the cursor cell, honoring
//!   per-monitor DPI.
//! - UTF-16 to UTF-8 conversion for committed text, including surrogate
//!   pairs, matching the UTF-8 strings sent by `window::session_bridge`.
//!
//! No OS calls are made in the skeleton.
