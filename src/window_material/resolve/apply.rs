// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-OS material apply dispatch.

use super::super::platform::PlatformInfo;
use super::super::types::MaterialRequest;

/// Applies a material request through the adapter for the running OS.
///
/// `handle` is an opaque native window identifier supplied by the window
/// layer: an `HWND` on Windows and a reserved identifier on Unix and macOS.
/// The function never panics; unsupported effects and failed OS calls resolve
/// to an opaque fallback with a reason.
pub fn apply_material(
    handle: isize,
    request: MaterialRequest,
    platform: PlatformInfo,
) -> crate::window_material::MaterialResolution {
    #[cfg(windows)]
    {
        crate::windows::window_material::apply_material(handle, request, platform)
    }
    #[cfg(all(target_os = "macos", not(windows)))]
    {
        crate::macos::window_material::apply_material(handle, request, platform)
    }
    #[cfg(all(unix, not(target_os = "macos"), not(windows)))]
    {
        crate::unix::window_material::apply_material(handle, request, platform)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = handle;
        super::algorithm::resolve_material(request, platform)
    }
}
