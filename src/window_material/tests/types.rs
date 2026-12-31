// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests for material type identifiers, predicates and builders.

use crate::window_material::{MaterialRequest, TransparencyFallback, WindowMaterial};

#[test]
fn material_identifiers_and_predicates() {
    let expected = [
        (WindowMaterial::Solid, "solid", false, false),
        (WindowMaterial::Transparent, "transparent", false, false),
        (WindowMaterial::Blur, "blur", true, false),
        (WindowMaterial::Acrylic, "acrylic", true, true),
        (WindowMaterial::Mica, "mica", true, true),
        (WindowMaterial::Vibrancy, "vibrancy", true, true),
    ];
    for (material, name, blur, vendor) in expected {
        assert_eq!(material.as_str(), name);
        assert_eq!(material.requires_compositor_blur(), blur);
        assert_eq!(material.is_vendor_specific(), vendor);
    }
}

#[test]
fn request_defaults_and_builders() {
    let default = MaterialRequest::default();
    assert_eq!(default.requested, WindowMaterial::Solid);
    assert!(!default.blur);
    assert!(default.respect_reduced_transparency);
    assert_eq!(default.fallback, TransparencyFallback::Solid);
    assert_eq!(default.prefer, None);

    let built = MaterialRequest::new(WindowMaterial::Mica)
        .with_blur(true)
        .with_respect_reduced_transparency(false)
        .with_fallback(TransparencyFallback::Dim)
        .with_prefer(Some(WindowMaterial::Acrylic));
    assert_eq!(built.requested, WindowMaterial::Mica);
    assert!(built.blur);
    assert!(!built.respect_reduced_transparency);
    assert_eq!(built.fallback, TransparencyFallback::Dim);
    assert_eq!(built.prefer, Some(WindowMaterial::Acrylic));
}
