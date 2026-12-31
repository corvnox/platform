// SPDX-License-Identifier: GPL-3.0-or-later

//! Core material resolution algorithm.

use super::super::platform::PlatformInfo;
use super::super::types::{MaterialRequest, MaterialResolution, WindowMaterial};
use super::fallback::{desired_material, fallback_material, resolution, unsupported_reason};

/// Resolves a material request against injected platform capabilities.
///
/// Resolution follows this order:
///
/// 1. An explicit [`MaterialRequest::prefer`] overrides `requested`.
/// 2. Generic background: without an explicit preference, `blur` upgrades a
///    non-vendor-specific request to [`WindowMaterial::Blur`].
/// 3. Reduced transparency: when honoured and requested by the OS, the
///    requested effect is replaced by the configured fallback without blur.
/// 4. Capability check: an unsupported material may still use generic blur
///    when `blur` is set, otherwise it uses the configured fallback.
pub fn resolve_material(request: MaterialRequest, platform: PlatformInfo) -> MaterialResolution {
    let reduced = request.respect_reduced_transparency && platform.reduced_transparency;
    let desired = desired_material(request);

    if desired == WindowMaterial::Solid {
        return resolution(
            request,
            platform,
            WindowMaterial::Solid,
            false,
            reduced,
            None,
        );
    }

    if reduced {
        let applied = fallback_material(request.fallback, platform);
        return resolution(
            request,
            platform,
            applied,
            false,
            true,
            Some("reduced-transparency"),
        );
    }

    if platform.supports(desired) {
        let compositor_blur = platform.compositor_blur && desired.requires_compositor_blur();
        return resolution(request, platform, desired, compositor_blur, false, None);
    }

    if request.blur && desired != WindowMaterial::Blur && platform.supports(WindowMaterial::Blur) {
        return resolution(
            request,
            platform,
            WindowMaterial::Blur,
            platform.compositor_blur,
            false,
            Some("generic-blur-fallback"),
        );
    }

    let applied = fallback_material(request.fallback, platform);
    resolution(
        request,
        platform,
        applied,
        false,
        false,
        Some(unsupported_reason(desired)),
    )
}
