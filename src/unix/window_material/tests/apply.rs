// SPDX-License-Identifier: GPL-3.0-or-later

//! Apply no-op and reduced-transparency detection tests.

use super::super::hints::HYPRLAND_HINT;
use super::fixtures::env;
use crate::unix::window_material::{apply_material, detect, detect_from_env};
use crate::window_material::{
    HostPlatform, MaterialRequest, TransparencyFallback, WindowMaterial, resolve_material,
};

#[test]
fn linux_never_claims_reduced_transparency() {
    for pairs in [
        &[("HYPRLAND_INSTANCE_SIGNATURE", "x")][..],
        &[("KDE_FULL_SESSION", "1")][..],
        &[("XDG_CURRENT_DESKTOP", "GNOME")][..],
        &[("DISPLAY", ":0")][..],
        &[][..],
    ] {
        assert!(!detect_from_env(&env(pairs)).reduced_transparency);
    }
}

#[test]
fn apply_is_noop_and_uses_resolution() {
    let info = detect_from_env(&env(&[
        ("HYPRLAND_INSTANCE_SIGNATURE", "wayland-1"),
        ("WAYLAND_DISPLAY", "wayland-1"),
    ]));
    let request = MaterialRequest {
        requested: WindowMaterial::Mica,
        blur: true,
        respect_reduced_transparency: true,
        fallback: TransparencyFallback::Solid,
        prefer: None,
    };
    let expected = resolve_material(request, info);
    assert_eq!(apply_material(0, request, info), expected);
    assert_eq!(apply_material(42, request, info), expected);
    assert_eq!(expected.applied, WindowMaterial::Blur);
    assert!(expected.compositor_blur);
    assert_eq!(expected.fallback_reason, Some("generic-blur-fallback"));
    assert_eq!(expected.hint, Some(HYPRLAND_HINT));
}

#[test]
fn current_info_uses_linux_host() {
    assert_eq!(detect().host, HostPlatform::Linux);
}
