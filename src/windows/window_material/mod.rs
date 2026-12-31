// SPDX-License-Identifier: GPL-3.0-or-later

//! Windows DWM backdrop adapter for window materials.
//!
//! The adapter maps [`crate::window_material::WindowMaterial`] values onto
//! `DWMWA_SYSTEMBACKDROP_TYPE`
//! and extends the DWM frame for transient acrylic backdrops. Only the `dwmapi`
//! functions below are called, and every `unsafe` block carries a `SAFETY`
//! invariant. Unsupported effects, null handles and failed DWM calls resolve
//! to an opaque solid fallback with a reason; the adapter never panics.
//!
//! Plain [`crate::window_material::WindowMaterial::Transparent`] and
//! [`crate::window_material::WindowMaterial::Vibrancy`] have no DWM backdrop
//! equivalent here and always fall back to solid.

mod apply;
mod backdrop;
mod dark_mode;
mod fallback;
mod ffi;
mod options;

pub use apply::{apply_material, apply_material_with_options};
pub use dark_mode::set_immersive_dark_mode;
pub use options::WindowsBackdropOptions;
