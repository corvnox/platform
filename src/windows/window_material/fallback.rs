// SPDX-License-Identifier: GPL-3.0-or-later

//! Solid fallback resolution helper.

use crate::window_material::{MaterialResolution, WindowMaterial};

pub(super) fn solid_failure(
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
