// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests for reduced-transparency fallback handling.

use super::fixtures::{bare, full};
use crate::window_material::{
    HostPlatform, MaterialRequest, PlatformInfo, TransparencyFallback, WindowMaterial,
    resolve_material,
};

#[test]
fn reduced_transparency_forces_fallback_before_effects() {
    let mut platform = full(HostPlatform::Linux);
    platform.reduced_transparency = true;

    let request = MaterialRequest::new(WindowMaterial::Mica);
    let resolved = resolve_material(request, platform);
    assert_eq!(resolved.applied, WindowMaterial::Solid);
    assert!(resolved.reduced_transparency);
    assert!(!resolved.compositor_blur);
    assert_eq!(resolved.fallback_reason, Some("reduced-transparency"));

    let ignored =
        MaterialRequest::new(WindowMaterial::Mica).with_respect_reduced_transparency(false);
    let resolved = resolve_material(ignored, platform);
    assert_eq!(resolved.applied, WindowMaterial::Mica);
    assert!(!resolved.reduced_transparency);
    assert_eq!(resolved.fallback_reason, None);

    let blurred = MaterialRequest::new(WindowMaterial::Transparent).with_blur(true);
    let resolved = resolve_material(blurred, platform);
    assert_eq!(resolved.applied, WindowMaterial::Solid);
    assert!(resolved.reduced_transparency);

    let solid = resolve_material(MaterialRequest::new(WindowMaterial::Solid), platform);
    assert_eq!(solid.applied, WindowMaterial::Solid);
    assert!(solid.reduced_transparency);
    assert_eq!(solid.fallback_reason, None);
}

#[test]
fn reduced_transparency_respects_fallback_strategy() {
    let mut platform = full(HostPlatform::Linux);
    platform.reduced_transparency = true;

    let dim = resolve_material(
        MaterialRequest::new(WindowMaterial::Blur).with_fallback(TransparencyFallback::Dim),
        platform,
    );
    assert_eq!(dim.applied, WindowMaterial::Transparent);
    assert!(dim.reduced_transparency);
    assert!(!dim.compositor_blur);
    assert_eq!(dim.fallback_reason, Some("reduced-transparency"));

    let dim_solid_only = resolve_material(
        MaterialRequest::new(WindowMaterial::Blur).with_fallback(TransparencyFallback::Dim),
        PlatformInfo {
            reduced_transparency: true,
            ..bare(HostPlatform::Linux)
        },
    );
    assert_eq!(dim_solid_only.applied, WindowMaterial::Solid);
    assert!(dim_solid_only.reduced_transparency);

    let none = resolve_material(
        MaterialRequest::new(WindowMaterial::Blur).with_fallback(TransparencyFallback::None),
        platform,
    );
    assert_eq!(none.applied, WindowMaterial::Solid);
    assert!(none.reduced_transparency);
    assert_eq!(none.fallback_reason, Some("reduced-transparency"));
}
