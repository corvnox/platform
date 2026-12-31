// SPDX-License-Identifier: GPL-3.0-or-later

//! Runtime host capability detection.

use super::info::PlatformInfo;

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
        PlatformInfo::unavailable(super::host::HostPlatform::Other)
    }
}
