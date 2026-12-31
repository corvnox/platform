// SPDX-License-Identifier: GPL-3.0-or-later

//! Window compositor or display backend.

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
