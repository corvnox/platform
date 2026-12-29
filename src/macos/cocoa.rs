// SPDX-License-Identifier: GPL-3.0-or-later

//! Planned Cocoa/AppKit adapters (skeleton; no implementation yet).
//!
//! Scope for a future implementation:
//!
//! - Thin AppKit hooks used by `window::hosts::macos`: `NSApplication`
//!   activation policy and delegate bridge, native menu bar construction,
//!   titlebar/traffic-light layout, fullscreen transitions and window state
//!   restoration.
//! - Placement of the wgpu `CAMetalLayer` view inside the AppKit window; the
//!   event loop and rendering stay in `window::app` and `window::gpu`.
//! - No terminal state, VT parsing or session logic lives here.
//!
//! No OS calls are made in the skeleton.
