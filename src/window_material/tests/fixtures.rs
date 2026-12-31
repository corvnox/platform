// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared platform fixtures for material tests.

use crate::window_material::{Compositor, HostPlatform, PlatformInfo, WindowMaterial};

pub(super) const ALL_MATERIALS: [WindowMaterial; 6] = [
    WindowMaterial::Solid,
    WindowMaterial::Transparent,
    WindowMaterial::Blur,
    WindowMaterial::Acrylic,
    WindowMaterial::Mica,
    WindowMaterial::Vibrancy,
];

pub(super) fn full(host: HostPlatform) -> PlatformInfo {
    PlatformInfo {
        host,
        compositor: Compositor::Unknown,
        compositor_blur: true,
        supports_transparent: true,
        supports_blur: true,
        supports_acrylic: true,
        supports_mica: true,
        supports_vibrancy: true,
        reduced_transparency: false,
        hint: Some("test-hint"),
    }
}

pub(super) fn bare(host: HostPlatform) -> PlatformInfo {
    PlatformInfo {
        host,
        compositor: Compositor::Unknown,
        compositor_blur: false,
        supports_transparent: false,
        supports_blur: false,
        supports_acrylic: false,
        supports_mica: false,
        supports_vibrancy: false,
        reduced_transparency: false,
        hint: None,
    }
}

pub(super) fn narrow() -> PlatformInfo {
    PlatformInfo {
        compositor: Compositor::Hyprland,
        compositor_blur: true,
        supports_transparent: true,
        supports_blur: true,
        hint: Some("narrow-hint"),
        ..bare(HostPlatform::Linux)
    }
}
