// SPDX-License-Identifier: GPL-3.0-or-later

//! Immersive dark mode attribute helper.

use core::ffi::c_void;
use core::mem::size_of;

use super::ffi::{
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_USE_IMMERSIVE_DARK_MODE_LEGACY, dwm_set_window_attribute,
};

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
