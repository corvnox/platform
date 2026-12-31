// SPDX-License-Identifier: GPL-3.0-or-later

//! Requested window background material.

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
