// SPDX-License-Identifier: GPL-3.0-or-later

//! Isolated `dwmapi` FFI declarations and constants.

use core::ffi::c_void;

pub(super) const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
pub(super) const DWMWA_USE_IMMERSIVE_DARK_MODE_LEGACY: u32 = 19;
pub(super) const DWMWA_SYSTEMBACKDROP_TYPE: u32 = 38;

pub(super) const DWMSBT_NONE: u32 = 1;
pub(super) const DWMSBT_MAINWINDOW: u32 = 2;
pub(super) const DWMSBT_TRANSIENTWINDOW: u32 = 3;

#[repr(C)]
pub(super) struct Margins {
    pub(super) cx_left_width: i32,
    pub(super) cx_right_width: i32,
    pub(super) cy_top_height: i32,
    pub(super) cy_bottom_height: i32,
}

pub(super) const MARGINS_FULL: Margins = Margins {
    cx_left_width: -1,
    cx_right_width: -1,
    cy_top_height: -1,
    cy_bottom_height: -1,
};

pub(super) const MARGINS_NONE: Margins = Margins {
    cx_left_width: 0,
    cx_right_width: 0,
    cy_top_height: 0,
    cy_bottom_height: 0,
};

#[link(name = "dwmapi")]
unsafe extern "system" {
    #[link_name = "DwmSetWindowAttribute"]
    pub(super) fn dwm_set_window_attribute(
        hwnd: *mut c_void,
        attribute: u32,
        value: *const c_void,
        value_size: u32,
    ) -> i32;

    #[link_name = "DwmExtendFrameIntoClientArea"]
    pub(super) fn dwm_extend_frame_into_client_area(
        hwnd: *mut c_void,
        margins: *const Margins,
    ) -> i32;
}
