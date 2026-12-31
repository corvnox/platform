// SPDX-License-Identifier: GPL-3.0-or-later

//! Public Windows material application entry points.

use crate::window_material::{
    MaterialRequest, MaterialResolution, PlatformInfo, WindowMaterial, resolve_material,
};

use super::backdrop::{extend_frame, reset_frame, set_backdrop};
use super::dark_mode::set_immersive_dark_mode;
use super::fallback::solid_failure;
use super::ffi::{DWMSBT_MAINWINDOW, DWMSBT_NONE, DWMSBT_TRANSIENTWINDOW};
use super::options::WindowsBackdropOptions;

/// Applies a request with default options.
pub fn apply_material(
    handle: isize,
    request: MaterialRequest,
    platform: PlatformInfo,
) -> MaterialResolution {
    apply_material_with_options(handle, request, platform, WindowsBackdropOptions::default())
}

/// Resolves and applies a request to the window identified by `handle`.
///
/// `handle` is the raw `HWND` value supplied by the caller. A zero handle is
/// rejected before any FFI call and resolves to solid fallback.
pub fn apply_material_with_options(
    handle: isize,
    request: MaterialRequest,
    platform: PlatformInfo,
    options: WindowsBackdropOptions,
) -> MaterialResolution {
    let resolution = resolve_material(request, platform);

    if resolution.applied == WindowMaterial::Solid {
        if handle != 0 {
            if let Some(dark) = options.dark_mode {
                let _ = set_immersive_dark_mode(handle, dark);
            }
            let _ = set_backdrop(handle, DWMSBT_NONE);
            let _ = reset_frame(handle);
        }
        return resolution;
    }

    if handle == 0 {
        return solid_failure(
            resolution,
            "invalid-hwnd",
            "window handle is null; using solid fallback",
        );
    }

    if let Some(dark) = options.dark_mode {
        let _ = set_immersive_dark_mode(handle, dark);
    }

    let backdrop = match resolution.applied {
        WindowMaterial::Blur | WindowMaterial::Acrylic => DWMSBT_TRANSIENTWINDOW,
        WindowMaterial::Mica => DWMSBT_MAINWINDOW,
        WindowMaterial::Transparent => {
            return solid_failure(
                resolution,
                "dwm-transparent-unsupported",
                "DWM backdrops do not provide plain transparency; using solid fallback",
            );
        }
        WindowMaterial::Vibrancy => {
            return solid_failure(
                resolution,
                "dwm-vibrancy-unsupported",
                "DWM has no vibrancy backdrop; using solid fallback",
            );
        }
        WindowMaterial::Solid => return resolution,
    };

    let backdrop_ok = set_backdrop(handle, backdrop);
    let frame_ok = if matches!(
        resolution.applied,
        WindowMaterial::Blur | WindowMaterial::Acrylic
    ) {
        extend_frame(handle)
    } else {
        true
    };

    if backdrop_ok && frame_ok {
        return resolution;
    }

    let _ = set_backdrop(handle, DWMSBT_NONE);
    let _ = reset_frame(handle);
    solid_failure(
        resolution,
        "dwm-backdrop-unavailable",
        "DWM rejected the backdrop request; using solid fallback",
    )
}
