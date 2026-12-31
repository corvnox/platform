// SPDX-License-Identifier: GPL-3.0-or-later

//! Test for per-OS apply dispatch.

use super::fixtures::narrow;
use crate::window_material::{MaterialRequest, WindowMaterial, apply_material, resolve_material};

#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn apply_material_dispatches_to_linux_noop() {
    let platform = narrow();
    let request = MaterialRequest::new(WindowMaterial::Acrylic).with_blur(true);
    let expected = resolve_material(request, platform);
    assert_eq!(apply_material(7, request, platform), expected);
}
