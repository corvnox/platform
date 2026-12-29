// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure material resolution and per-OS apply dispatch.

use super::platform::PlatformInfo;
use super::types::{MaterialRequest, MaterialResolution, TransparencyFallback, WindowMaterial};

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

/// Applies a material request through the adapter for the running OS.
///
/// `handle` is an opaque native window identifier supplied by the window
/// layer: an `HWND` on Windows and a reserved identifier on Unix and macOS.
/// The function never panics; unsupported effects and failed OS calls resolve
/// to an opaque fallback with a reason.
pub fn apply_material(
    handle: isize,
    request: MaterialRequest,
    platform: PlatformInfo,
) -> MaterialResolution {
    #[cfg(windows)]
    {
        crate::windows::window_material::apply_material(handle, request, platform)
    }
    #[cfg(all(target_os = "macos", not(windows)))]
    {
        crate::macos::window_material::apply_material(handle, request, platform)
    }
    #[cfg(all(unix, not(target_os = "macos"), not(windows)))]
    {
        crate::unix::window_material::apply_material(handle, request, platform)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = handle;
        resolve_material(request, platform)
    }
}

fn desired_material(request: MaterialRequest) -> WindowMaterial {
    if let Some(prefer) = request.prefer {
        return prefer;
    }
    if request.blur && !request.requested.is_vendor_specific() {
        return WindowMaterial::Blur;
    }
    request.requested
}

fn fallback_material(fallback: TransparencyFallback, platform: PlatformInfo) -> WindowMaterial {
    match fallback {
        TransparencyFallback::Solid | TransparencyFallback::None => WindowMaterial::Solid,
        TransparencyFallback::Dim if platform.supports_transparent => WindowMaterial::Transparent,
        TransparencyFallback::Dim => WindowMaterial::Solid,
    }
}

fn unsupported_reason(material: WindowMaterial) -> &'static str {
    match material {
        WindowMaterial::Solid => "material-unsupported",
        WindowMaterial::Transparent => "transparent-unsupported",
        WindowMaterial::Blur => "blur-unsupported",
        WindowMaterial::Acrylic => "acrylic-unsupported",
        WindowMaterial::Mica => "mica-unsupported",
        WindowMaterial::Vibrancy => "vibrancy-unsupported",
    }
}

fn resolution(
    request: MaterialRequest,
    platform: PlatformInfo,
    applied: WindowMaterial,
    compositor_blur: bool,
    reduced_transparency: bool,
    fallback_reason: Option<&'static str>,
) -> MaterialResolution {
    MaterialResolution {
        requested: request.requested,
        applied,
        compositor_blur,
        reduced_transparency,
        fallback_reason,
        hint: platform.hint,
    }
}
