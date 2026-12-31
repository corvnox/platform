// SPDX-License-Identifier: GPL-3.0-or-later

//! No-op Linux material application.

use crate::window_material::{MaterialRequest, MaterialResolution, PlatformInfo, resolve_material};

/// Resolves the request without performing OS calls.
///
/// Blur and acrylic are managed by the compositor, so the Linux adapter is a
/// no-op that ignores `handle` and returns the pure resolution.
pub fn apply_material(
    _handle: isize,
    request: MaterialRequest,
    platform: PlatformInfo,
) -> MaterialResolution {
    resolve_material(request, platform)
}
