// SPDX-License-Identifier: GPL-3.0-or-later

//! Platform capability description consumed by [`super::resolve_material`].

use super::types::WindowMaterial;

/// Host operating system family relevant to window materials.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HostPlatform {
    /// Linux or another Unix-like host using a compositor.
    Linux,
    /// Microsoft Windows with DWM.
    Windows,
    /// Apple macOS with AppKit.
    MacOs,
    /// Any other target without a specialized adapter.
    Other,
}

impl HostPlatform {
    /// Stable lower-case identifier for diagnostics.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Windows => "windows",
            Self::MacOs => "macos",
            Self::Other => "other",
        }
    }
}

/// Detected window compositor or display backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Compositor {
    /// No supported compositor was detected.
    Unknown,
    /// Hyprland Wayland compositor.
    Hyprland,
    /// KDE KWin compositor, Wayland or X11.
    KWin,
    /// GNOME Mutter compositor.
    Mutter,
    /// Sway Wayland compositor.
    Sway,
    /// Unrecognized Wayland compositor.
    WaylandGeneric,
    /// X11 server; blur depends on an optional compositing manager.
    X11,
    /// Windows Desktop Window Manager.
    Dwm,
    /// macOS AppKit window server.
    AppKit,
}

impl Compositor {
    /// Stable lower-case identifier for diagnostics.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Hyprland => "hyprland",
            Self::KWin => "kwin",
            Self::Mutter => "mutter",
            Self::Sway => "sway",
            Self::WaylandGeneric => "wayland",
            Self::X11 => "x11",
            Self::Dwm => "dwm",
            Self::AppKit => "appkit",
        }
    }
}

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
    /// [`WindowMaterial::Transparent`] resolves through the request fallback.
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

/// Detects capabilities for the running host.
///
/// Linux inspects environment variables through the pure probe in
/// `crate::unix::window_material`. Windows and macOS use their fixed adapter
/// descriptions. Other targets report an unavailable implementation.
pub fn current_platform_info() -> PlatformInfo {
    #[cfg(windows)]
    {
        PlatformInfo::windows()
    }
    #[cfg(target_os = "macos")]
    {
        PlatformInfo::macos()
    }
    #[cfg(all(unix, not(target_os = "macos"), not(windows)))]
    {
        crate::unix::window_material::detect()
    }
    #[cfg(not(any(unix, windows)))]
    {
        PlatformInfo::unavailable(HostPlatform::Other)
    }
}
