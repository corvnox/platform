// SPDX-License-Identifier: GPL-3.0-or-later

//! macOS window-material adapter contract.
//!
//! The native `NSVisualEffectView`/`NSGlassEffectView` backend is not
//! implemented yet, so this adapter never claims vibrancy support and never
//! performs Objective-C FFI. It keeps the portable contract in place for a
//! future backend that will wrap an `NSWindow`/`NSView` safely and carry its
//! own `SAFETY` invariants.
//!
//! Until then every non-solid resolution is reported as an opaque solid
//! fallback with a pending-backend reason. `handle` is reserved for the raw
//! `NSWindow` identifier and is not dereferenced.

use crate::window_material::{
    MaterialRequest, MaterialResolution, PlatformInfo, WindowMaterial, resolve_material,
};

/// False while the native AppKit vibrancy backend is pending.
pub const NATIVE_BACKEND_AVAILABLE: bool = false;

/// Whether the native AppKit vibrancy backend can apply materials.
pub const fn supports_native_vibrancy() -> bool {
    NATIVE_BACKEND_AVAILABLE
}

/// Resolves a request and returns the honest fallback for the pending backend.
pub fn apply_material(
    _handle: isize,
    request: MaterialRequest,
    platform: PlatformInfo,
) -> MaterialResolution {
    let resolution = resolve_material(request, platform);
    if resolution.applied == WindowMaterial::Solid {
        return resolution;
    }
    MaterialResolution {
        requested: resolution.requested,
        applied: WindowMaterial::Solid,
        compositor_blur: false,
        reduced_transparency: resolution.reduced_transparency,
        fallback_reason: Some("macos-material-backend-pending"),
        hint: Some(
            "macOS NSVisualEffectView/NSGlassEffectView backend pending; using solid fallback",
        ),
    }
}
