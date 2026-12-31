// SPDX-License-Identifier: GPL-3.0-or-later

//! Injected platform capability description.

use super::compositor::Compositor;
use super::host::HostPlatform;

/// Injected, pure description of the host's window-material capabilities.
///
/// All fields are public so tests and platform probes can construct the value
/// directly without touching the live operating system.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlatformInfo {
    /// Host operating system family.
    pub host: HostPlatform,
    /// Detected compositor or display backend.
    pub compositor: Compositor,
    /// True only when the compositor itself performs blur.
    pub compositor_blur: bool,
    /// Whether transparent backgrounds are supported.
    pub supports_transparent: bool,
    /// Whether generic compositor blur is supported.
    pub supports_blur: bool,
    /// Whether DWM acrylic is supported.
    pub supports_acrylic: bool,
    /// Whether DWM Mica is supported.
    pub supports_mica: bool,
    /// Whether AppKit vibrancy is supported by the compiled adapter.
    pub supports_vibrancy: bool,
    /// Operating system reduced-transparency preference.
    pub reduced_transparency: bool,
    /// Static instruction for enabling blur on this platform.
    pub hint: Option<&'static str>,
}

impl PlatformInfo {
    /// Describes a Windows host with DWM backdrop support.
    ///
    /// Plain transparency is not provided by the DWM backdrop adapter, so
    /// [`crate::window_material::WindowMaterial::Transparent`] resolves through
    /// the request fallback.
    pub const fn windows() -> Self {
        Self {
            host: HostPlatform::Windows,
            compositor: Compositor::Dwm,
            compositor_blur: true,
            supports_transparent: false,
            supports_blur: true,
            supports_acrylic: true,
            supports_mica: true,
            supports_vibrancy: false,
            reduced_transparency: false,
            hint: None,
        }
    }

    /// Describes a macOS host without claiming an unimplemented native
    /// vibrancy backend.
    pub const fn macos() -> Self {
        Self {
            host: HostPlatform::MacOs,
            compositor: Compositor::AppKit,
            compositor_blur: false,
            supports_transparent: false,
            supports_blur: false,
            supports_acrylic: false,
            supports_mica: false,
            supports_vibrancy: false,
            reduced_transparency: false,
            hint: Some("macOS vibrancy/glass backend pending; using solid fallback"),
        }
    }

    /// Describes a host with no supported material backend.
    pub const fn unavailable(host: HostPlatform) -> Self {
        Self {
            host,
            compositor: Compositor::Unknown,
            compositor_blur: false,
            supports_transparent: false,
            supports_blur: false,
            supports_acrylic: false,
            supports_mica: false,
            supports_vibrancy: false,
            reduced_transparency: false,
            hint: Some("no supported window-material backend detected"),
        }
    }
}
