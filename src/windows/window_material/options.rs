// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-window Windows backdrop options.

/// Optional per-window settings for the Windows adapter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WindowsBackdropOptions {
    /// When set, applies `DWMWA_USE_IMMERSIVE_DARK_MODE` with the given value.
    pub dark_mode: Option<bool>,
}
