// SPDX-License-Identifier: GPL-3.0-or-later

//! DWM system backdrop and frame extension helpers.

use core::ffi::c_void;
use core::mem::size_of;

use super::ffi::{
    DWMWA_SYSTEMBACKDROP_TYPE, MARGINS_FULL, MARGINS_NONE, Margins,
    dwm_extend_frame_into_client_area, dwm_set_window_attribute,
};

pub(super) fn set_backdrop(handle: isize, kind: u32) -> bool {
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

pub(super) fn extend_frame(handle: isize) -> bool {
    set_margins(handle, &MARGINS_FULL)
}

pub(super) fn reset_frame(handle: isize) -> bool {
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
