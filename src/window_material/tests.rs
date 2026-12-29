// SPDX-License-Identifier: GPL-3.0-or-later

//! Unit tests for the pure material matrix and fallbacks.

use super::{
    Compositor, HostPlatform, MaterialRequest, PlatformInfo, TransparencyFallback, WindowMaterial,
    apply_material, resolve_material,
};

const ALL_MATERIALS: [WindowMaterial; 6] = [
    WindowMaterial::Solid,
    WindowMaterial::Transparent,
    WindowMaterial::Blur,
    WindowMaterial::Acrylic,
    WindowMaterial::Mica,
    WindowMaterial::Vibrancy,
];

fn full(host: HostPlatform) -> PlatformInfo {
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

fn bare(host: HostPlatform) -> PlatformInfo {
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

fn narrow() -> PlatformInfo {
    PlatformInfo {
        compositor: Compositor::Hyprland,
        compositor_blur: true,
        supports_transparent: true,
        supports_blur: true,
        hint: Some("narrow-hint"),
        ..bare(HostPlatform::Linux)
    }
}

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

#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn apply_material_dispatches_to_linux_noop() {
    let platform = narrow();
    let request = MaterialRequest::new(WindowMaterial::Acrylic).with_blur(true);
    let expected = resolve_material(request, platform);
    assert_eq!(apply_material(7, request, platform), expected);
}
