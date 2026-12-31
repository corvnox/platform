// SPDX-License-Identifier: GPL-3.0-or-later

//! Portable material request builder.

use super::fallback::TransparencyFallback;
use super::material::WindowMaterial;

/// Portable material request supplied by the window layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MaterialRequest {
    /// Material asked for by the window configuration.
    pub requested: WindowMaterial,
    /// Allow substituting generic compositor blur when the concrete material
    /// is unavailable.
    pub blur: bool,
    /// Honour the operating system's reduced-transparency preference.
    pub respect_reduced_transparency: bool,
    /// Strategy used for fallbacks.
    pub fallback: TransparencyFallback,
    /// Explicit user preference that overrides `requested`.
    pub prefer: Option<WindowMaterial>,
}

impl MaterialRequest {
    /// Creates a request for `requested` that respects reduced transparency
    /// and falls back to an opaque background.
    pub const fn new(requested: WindowMaterial) -> Self {
        Self {
            requested,
            blur: false,
            respect_reduced_transparency: true,
            fallback: TransparencyFallback::Solid,
            prefer: None,
        }
    }

    /// Enables or disables generic background-blur substitution.
    pub const fn with_blur(mut self, blur: bool) -> Self {
        self.blur = blur;
        self
    }

    /// Sets whether reduced transparency is honoured.
    pub const fn with_respect_reduced_transparency(mut self, respect: bool) -> Self {
        self.respect_reduced_transparency = respect;
        self
    }

    /// Sets the fallback strategy.
    pub const fn with_fallback(mut self, fallback: TransparencyFallback) -> Self {
        self.fallback = fallback;
        self
    }

    /// Sets an explicit preferred material.
    pub const fn with_prefer(mut self, prefer: Option<WindowMaterial>) -> Self {
        self.prefer = prefer;
        self
    }
}

impl Default for MaterialRequest {
    fn default() -> Self {
        Self::new(WindowMaterial::Solid)
    }
}
