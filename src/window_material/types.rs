// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure material request and resolution data types.

/// Requested window background material.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WindowMaterial {
    /// Opaque window background.
    Solid,
    /// Transparent window background without compositor blur.
    Transparent,
    /// Generic compositor-managed background blur.
    Blur,
    /// Windows DWM acrylic backdrop.
    Acrylic,
    /// Windows DWM Mica backdrop.
    Mica,
    /// macOS AppKit vibrancy/glass material.
    Vibrancy,
}

impl WindowMaterial {
    /// Stable lower-case identifier used by configuration and diagnostics.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Transparent => "transparent",
            Self::Blur => "blur",
            Self::Acrylic => "acrylic",
            Self::Mica => "mica",
            Self::Vibrancy => "vibrancy",
        }
    }

    /// Whether applying this material needs compositor-managed blur.
    pub const fn requires_compositor_blur(self) -> bool {
        matches!(
            self,
            Self::Blur | Self::Acrylic | Self::Mica | Self::Vibrancy
        )
    }

    /// Whether this material targets a vendor-specific backdrop effect.
    pub const fn is_vendor_specific(self) -> bool {
        matches!(self, Self::Acrylic | Self::Mica | Self::Vibrancy)
    }
}

/// Strategy used when the requested material cannot be applied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TransparencyFallback {
    /// Use an opaque [`WindowMaterial::Solid`] background.
    #[default]
    Solid,
    /// Use a translucent [`WindowMaterial::Transparent`] background without
    /// compositor blur when the platform supports transparency, otherwise
    /// [`WindowMaterial::Solid`].
    Dim,
    /// Apply no extra effect and report an opaque [`WindowMaterial::Solid`].
    None,
}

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

/// Result of resolving and applying a [`MaterialRequest`].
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
