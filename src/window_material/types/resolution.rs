// SPDX-License-Identifier: GPL-3.0-or-later

//! Resolved material outcome.

use super::material::WindowMaterial;

/// Result of resolving and applying a [`crate::window_material::MaterialRequest`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MaterialResolution {
    /// Material originally requested by the caller.
    pub requested: WindowMaterial,
    /// Material that is actually applied or requested from the compositor.
    pub applied: WindowMaterial,
    /// True only when the compositor itself owns the blur for `applied`.
    pub compositor_blur: bool,
    /// True when the OS reduced-transparency preference was active.
    pub reduced_transparency: bool,
    /// Static reason when the applied material differs from the requested one.
    pub fallback_reason: Option<&'static str>,
    /// Static instruction for enabling the effect on the current compositor.
    pub hint: Option<&'static str>,
}
