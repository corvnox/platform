// SPDX-License-Identifier: GPL-3.0-or-later

//! Material capability query.

use super::super::types::WindowMaterial;
use super::info::PlatformInfo;

impl PlatformInfo {
    /// Whether this platform can apply `material` directly.
    pub const fn supports(self, material: WindowMaterial) -> bool {
        match material {
            WindowMaterial::Solid => true,
            WindowMaterial::Transparent => self.supports_transparent,
            WindowMaterial::Blur => self.supports_blur,
            WindowMaterial::Acrylic => self.supports_acrylic,
            WindowMaterial::Mica => self.supports_mica,
            WindowMaterial::Vibrancy => self.supports_vibrancy,
        }
    }
}
