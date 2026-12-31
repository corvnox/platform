// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests for supported-material resolution paths.

use super::fixtures::{ALL_MATERIALS, full};
use crate::window_material::{HostPlatform, MaterialRequest, WindowMaterial, resolve_material};

#[test]
fn every_material_resolves_when_supported() {
    let platform = full(HostPlatform::Windows);
    for material in ALL_MATERIALS {
        let resolved = resolve_material(MaterialRequest::new(material), platform);
        assert_eq!(resolved.requested, material);
        assert_eq!(resolved.applied, material);
        assert_eq!(
            resolved.compositor_blur,
            material.requires_compositor_blur()
        );
        assert!(!resolved.reduced_transparency);
        assert_eq!(resolved.fallback_reason, None);
        assert_eq!(resolved.hint, Some("test-hint"));
    }
}

#[test]
fn explicit_prefer_wins_over_requested_and_generic_blur() {
    let platform = full(HostPlatform::Windows);
    let request = MaterialRequest::new(WindowMaterial::Mica)
        .with_blur(true)
        .with_prefer(Some(WindowMaterial::Acrylic));
    let resolved = resolve_material(request, platform);
    assert_eq!(resolved.requested, WindowMaterial::Mica);
    assert_eq!(resolved.applied, WindowMaterial::Acrylic);
    assert!(resolved.compositor_blur);
    assert_eq!(resolved.fallback_reason, None);

    let solid =
        MaterialRequest::new(WindowMaterial::Acrylic).with_prefer(Some(WindowMaterial::Solid));
    let resolved = resolve_material(solid, platform);
    assert_eq!(resolved.applied, WindowMaterial::Solid);
    assert!(!resolved.compositor_blur);
    assert_eq!(resolved.fallback_reason, None);

    let transparent = MaterialRequest::new(WindowMaterial::Mica)
        .with_blur(true)
        .with_prefer(Some(WindowMaterial::Transparent));
    let resolved = resolve_material(transparent, platform);
    assert_eq!(resolved.applied, WindowMaterial::Transparent);
    assert!(!resolved.compositor_blur);
}

#[test]
fn generic_background_upgrades_non_vendor_requests() {
    let platform = full(HostPlatform::Linux);
    for requested in [
        WindowMaterial::Solid,
        WindowMaterial::Transparent,
        WindowMaterial::Blur,
    ] {
        let resolved = resolve_material(MaterialRequest::new(requested).with_blur(true), platform);
        assert_eq!(resolved.requested, requested);
        assert_eq!(resolved.applied, WindowMaterial::Blur);
        assert!(resolved.compositor_blur);
        assert_eq!(resolved.fallback_reason, None);
    }

    for requested in [
        WindowMaterial::Acrylic,
        WindowMaterial::Mica,
        WindowMaterial::Vibrancy,
    ] {
        let resolved = resolve_material(MaterialRequest::new(requested).with_blur(true), platform);
        assert_eq!(resolved.applied, requested);
    }

    let plain = resolve_material(MaterialRequest::new(WindowMaterial::Transparent), platform);
    assert_eq!(plain.applied, WindowMaterial::Transparent);
}
