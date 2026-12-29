// SPDX-License-Identifier: GPL-3.0-or-later

//! Planned Windows DPI integration (skeleton; no implementation yet).
//!
//! Scope for a future implementation:
//!
//! - Per-monitor DPI awareness v2 declared through the application manifest
//!   (`packaging/windows/window.manifest`) and verified at startup.
//! - `WM_DPICHANGED`: adopt the suggested window rectangle, update the scale
//!   factor and notify the renderer so glyph metrics, cursor size, chrome
//!   dimensions and the wgpu surface follow the new monitor.
//! - Conversion helpers between logical pixels (config values) and physical
//!   surface pixels, keeping pane grid sizing consistent across monitors.
//!
//! No OS calls are made in the skeleton.
