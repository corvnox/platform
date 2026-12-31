// SPDX-License-Identifier: GPL-3.0-or-later

//! Host operating system family.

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
