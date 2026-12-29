// SPDX-License-Identifier: GPL-3.0-or-later

//! Windows DWM backdrop adapter for window materials.
//!
//! The adapter maps [`WindowMaterial`] values onto `DWMWA_SYSTEMBACKDROP_TYPE`
//! and extends the DWM frame for transient acrylic backdrops. Only the `dwmapi`
//! functions below are called, and every `unsafe` block carries a `SAFETY`
//! invariant. Unsupported effects, null handles and failed DWM calls resolve
//! to an opaque solid fallback with a reason; the adapter never panics.
//!
//! Plain [`WindowMaterial::Transparent`] and [`WindowMaterial::Vibrancy`] have
//! no DWM backdrop equivalent here and always fall back to solid.

use core::ffi::c_void;
use core::mem::size_of;

use crate::window_material::{
    MaterialRequest, MaterialResolution, PlatformInfo, WindowMaterial, resolve_material,
};

const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
const DWMWA_USE_IMMERSIVE_DARK_MODE_LEGACY: u32 = 19;
const DWMWA_SYSTEMBACKDROP_TYPE: u32 = 38;

const DWMSBT_NONE: u32 = 1;
const DWMSBT_MAINWINDOW: u32 = 2;
const DWMSBT_TRANSIENTWINDOW: u32 = 3;

#[repr(C)]
struct Margins {
    cx_left_width: i32,
    cx_right_width: i32,
    cy_top_height: i32,
    cy_bottom_height: i32,
}

const MARGINS_FULL: Margins = Margins {
    cx_left_width: -1,
    cx_right_width: -1,
    cy_top_height: -1,
    cy_bottom_height: -1,
};

const MARGINS_NONE: Margins = Margins {
    cx_left_width: 0,
    cx_right_width: 0,
    cy_top_height: 0,
    cy_bottom_height: 0,
};

#[link(name = "dwmapi")]
unsafe extern "system" {
    #[link_name = "DwmSetWindowAttribute"]
    fn dwm_set_window_attribute(
        hwnd: *mut c_void,
        attribute: u32,
        value: *const c_void,
        value_size: u32,
    ) -> i32;

    #[link_name = "DwmExtendFrameIntoClientArea"]
    fn dwm_extend_frame_into_client_area(hwnd: *mut c_void, margins: *const Margins) -> i32;
}

/// Optional per-window settings for the Windows adapter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WindowsBackdropOptions {
    /// When set, applies `DWMWA_USE_IMMERSIVE_DARK_MODE` with the given value.
    pub dark_mode: Option<bool>,
}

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

/// Applies `DWMWA_USE_IMMERSIVE_DARK_MODE`, trying the legacy attribute on
/// older Windows 10 builds.
pub fn set_immersive_dark_mode(handle: isize, dark: bool) -> bool {
    if handle == 0 {
        return false;
    }
    let hwnd = handle as *mut c_void;
    let value: i32 = i32::from(dark);
    let value_ptr = (&value as *const i32).cast::<c_void>();
    let value_size = size_of::<i32>() as u32;

    // SAFETY: `hwnd` is a non-null caller-supplied window handle; `value_ptr`
    // points to an initialized `i32` that stays alive for this call, and
    // `value_size` matches its size.
    let result = unsafe {
        dwm_set_window_attribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, value_ptr, value_size)
    };
    if result >= 0 {
        return true;
    }

    // SAFETY: `hwnd` and `value_ptr` remain valid exactly as above; attribute
    // 19 is the pre-20H1 spelling of the same boolean attribute.
    let legacy = unsafe {
        dwm_set_window_attribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE_LEGACY,
            value_ptr,
            value_size,
        )
    };
    legacy >= 0
}

fn set_backdrop(handle: isize, kind: u32) -> bool {
    if handle == 0 {
        return false;
    }
    let hwnd = handle as *mut c_void;
    let value = kind;

    // SAFETY: `hwnd` is a non-null caller-supplied window handle; `value` is
    // an initialized `u32` alive for the duration of the call and its size is
    // passed in bytes through `value_size`.
    let result = unsafe {
        dwm_set_window_attribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&value as *const u32).cast::<c_void>(),
            size_of::<u32>() as u32,
        )
    };
    result >= 0
}

fn extend_frame(handle: isize) -> bool {
    set_margins(handle, &MARGINS_FULL)
}

fn reset_frame(handle: isize) -> bool {
    set_margins(handle, &MARGINS_NONE)
}

fn set_margins(handle: isize, margins: &Margins) -> bool {
    if handle == 0 {
        return false;
    }

    // SAFETY: `handle` is non-null and converted to its raw window handle;
    // `margins` references a valid `Margins` value for the duration of the
    // call.
    let result = unsafe { dwm_extend_frame_into_client_area(handle as *mut c_void, margins) };
    result >= 0
}

fn solid_failure(
    resolution: MaterialResolution,
    reason: &'static str,
    hint: &'static str,
) -> MaterialResolution {
    MaterialResolution {
        requested: resolution.requested,
        applied: WindowMaterial::Solid,
        compositor_blur: false,
        reduced_transparency: resolution.reduced_transparency,
        fallback_reason: Some(reason),
        hint: Some(hint),
    }
}
