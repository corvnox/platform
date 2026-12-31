// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests for platform metadata and compositor blur reporting.

use super::fixtures::{ALL_MATERIALS, full};
use crate::window_material::{
    Compositor, HostPlatform, MaterialRequest, PlatformInfo, WindowMaterial, resolve_material,
};

#[test]
fn compositor_blur_reports_only_when_compositor_manages_blur() {
    let platform = PlatformInfo {
        supports_blur: true,
        supports_vibrancy: true,
        compositor_blur: false,
        ..full(HostPlatform::Linux)
    };
    let resolved = resolve_material(MaterialRequest::new(WindowMaterial::Blur), platform);
    assert_eq!(resolved.applied, WindowMaterial::Blur);
    assert!(!resolved.compositor_blur);

    let resolved = resolve_material(MaterialRequest::new(WindowMaterial::Vibrancy), platform);
    assert_eq!(resolved.applied, WindowMaterial::Vibrancy);
    assert!(!resolved.compositor_blur);
}

#[test]
fn platform_descriptions_are_honest() {
    let windows = PlatformInfo::windows();
    assert_eq!(windows.host, HostPlatform::Windows);
    assert_eq!(windows.compositor, Compositor::Dwm);
    assert!(windows.compositor_blur);
    assert!(windows.supports_blur);
    assert!(windows.supports_acrylic);
    assert!(windows.supports_mica);
    assert!(!windows.supports_vibrancy);
    assert!(!windows.supports_transparent);

    let macos = PlatformInfo::macos();
    assert_eq!(macos.host, HostPlatform::MacOs);
    assert_eq!(macos.compositor, Compositor::AppKit);
    assert!(!macos.compositor_blur);
    assert!(!macos.supports_transparent);
    assert!(!macos.supports_blur);
    assert!(!macos.supports_acrylic);
    assert!(!macos.supports_mica);
    assert!(!macos.supports_vibrancy);
    assert!(macos.hint.is_some());

    let other = PlatformInfo::unavailable(HostPlatform::Other);
    assert_eq!(other.host, HostPlatform::Other);
    assert_eq!(other.compositor, Compositor::Unknown);
    for material in ALL_MATERIALS {
        assert_eq!(other.supports(material), material == WindowMaterial::Solid);
    }
}

#[test]
fn platform_identifiers() {
    assert_eq!(HostPlatform::Linux.as_str(), "linux");
    assert_eq!(HostPlatform::Windows.as_str(), "windows");
    assert_eq!(HostPlatform::MacOs.as_str(), "macos");
    assert_eq!(HostPlatform::Other.as_str(), "other");
    assert_eq!(Compositor::Hyprland.as_str(), "hyprland");
    assert_eq!(Compositor::Dwm.as_str(), "dwm");
    assert_eq!(Compositor::AppKit.as_str(), "appkit");
}
