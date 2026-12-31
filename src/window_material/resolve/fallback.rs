// SPDX-License-Identifier: GPL-3.0-or-later

//! Resolution helper rules.

use super::super::platform::PlatformInfo;
use super::super::types::{
    MaterialRequest, MaterialResolution, TransparencyFallback, WindowMaterial,
};

pub(super) fn desired_material(request: MaterialRequest) -> WindowMaterial {
    if let Some(prefer) = request.prefer {
        return prefer;
    }
    if request.blur && !request.requested.is_vendor_specific() {
        return WindowMaterial::Blur;
    }
    request.requested
}

pub(super) fn fallback_material(
    fallback: TransparencyFallback,
    platform: PlatformInfo,
) -> WindowMaterial {
    match fallback {
        TransparencyFallback::Solid | TransparencyFallback::None => WindowMaterial::Solid,
        TransparencyFallback::Dim if platform.supports_transparent => WindowMaterial::Transparent,
        TransparencyFallback::Dim => WindowMaterial::Solid,
    }
}

pub(super) fn unsupported_reason(material: WindowMaterial) -> &'static str {
    match material {
        WindowMaterial::Solid => "material-unsupported",
        WindowMaterial::Transparent => "transparent-unsupported",
        WindowMaterial::Blur => "blur-unsupported",
        WindowMaterial::Acrylic => "acrylic-unsupported",
        WindowMaterial::Mica => "mica-unsupported",
        WindowMaterial::Vibrancy => "vibrancy-unsupported",
    }
}

pub(super) fn resolution(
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
