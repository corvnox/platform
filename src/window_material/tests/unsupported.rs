// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests for unsupported-material fallbacks.

use super::fixtures::{bare, narrow};
use crate::window_material::{
    HostPlatform, MaterialRequest, PlatformInfo, TransparencyFallback, WindowMaterial,
    resolve_material,
};

#[test]
fn unsupported_material_uses_generic_blur_when_allowed() {
    let platform = narrow();
    let resolved = resolve_material(
        MaterialRequest::new(WindowMaterial::Mica).with_blur(true),
        platform,
    );
    assert_eq!(resolved.requested, WindowMaterial::Mica);
    assert_eq!(resolved.applied, WindowMaterial::Blur);
    assert!(resolved.compositor_blur);
    assert_eq!(resolved.fallback_reason, Some("generic-blur-fallback"));
    assert_eq!(resolved.hint, Some("narrow-hint"));

    let no_blur = resolve_material(MaterialRequest::new(WindowMaterial::Mica), platform);
    assert_eq!(no_blur.applied, WindowMaterial::Solid);
    assert_eq!(no_blur.fallback_reason, Some("mica-unsupported"));
}

#[test]
fn unsupported_matrix_covers_each_material_and_fallback() {
    let reasons = [
        (WindowMaterial::Solid, "material-unsupported"),
        (WindowMaterial::Transparent, "transparent-unsupported"),
        (WindowMaterial::Blur, "blur-unsupported"),
        (WindowMaterial::Acrylic, "acrylic-unsupported"),
        (WindowMaterial::Mica, "mica-unsupported"),
        (WindowMaterial::Vibrancy, "vibrancy-unsupported"),
    ];
    let platform = bare(HostPlatform::Linux);
    for (material, reason) in reasons {
        if material == WindowMaterial::Solid {
            let resolved = resolve_material(MaterialRequest::new(material), platform);
            assert_eq!(resolved.applied, WindowMaterial::Solid);
            assert_eq!(resolved.fallback_reason, None);
            continue;
        }
        for fallback in [
            TransparencyFallback::Solid,
            TransparencyFallback::Dim,
            TransparencyFallback::None,
        ] {
            let resolved = resolve_material(
                MaterialRequest::new(material).with_fallback(fallback),
                platform,
            );
            assert_eq!(resolved.requested, material);
            assert_eq!(resolved.applied, WindowMaterial::Solid);
            assert!(!resolved.compositor_blur);
            assert_eq!(resolved.fallback_reason, Some(reason));
        }
    }
}

#[test]
fn fallback_dim_uses_transparency_only_when_supported() {
    let transparent_only = PlatformInfo {
        supports_transparent: true,
        ..bare(HostPlatform::Linux)
    };
    let resolved = resolve_material(
        MaterialRequest::new(WindowMaterial::Mica).with_fallback(TransparencyFallback::Dim),
        transparent_only,
    );
    assert_eq!(resolved.applied, WindowMaterial::Transparent);
    assert!(!resolved.compositor_blur);
    assert_eq!(resolved.fallback_reason, Some("mica-unsupported"));

    let resolved = resolve_material(
        MaterialRequest::new(WindowMaterial::Blur).with_fallback(TransparencyFallback::Dim),
        transparent_only,
    );
    assert_eq!(resolved.applied, WindowMaterial::Transparent);
    assert_eq!(resolved.fallback_reason, Some("blur-unsupported"));

    let resolved = resolve_material(
        MaterialRequest::new(WindowMaterial::Mica).with_fallback(TransparencyFallback::Solid),
        transparent_only,
    );
    assert_eq!(resolved.applied, WindowMaterial::Solid);
    assert_eq!(resolved.fallback_reason, Some("mica-unsupported"));
}
