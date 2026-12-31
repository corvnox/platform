// SPDX-License-Identifier: GPL-3.0-or-later

//! Transparency fallback strategy.

/// Strategy used when the requested material cannot be applied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TransparencyFallback {
    /// Use an opaque [`crate::window_material::WindowMaterial::Solid`] background.
    #[default]
    Solid,
    /// Use a translucent [`crate::window_material::WindowMaterial::Transparent`]
    /// background without compositor blur when the platform supports
    /// transparency, otherwise [`crate::window_material::WindowMaterial::Solid`].
    Dim,
    /// Apply no extra effect and report an opaque
    /// [`crate::window_material::WindowMaterial::Solid`].
    None,
}
