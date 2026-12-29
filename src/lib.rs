// SPDX-License-Identifier: GPL-3.0-or-later

//! OS and PTY adapter layer for Corvnox Terminal.
//!
//! `pty` holds the OS-neutral contracts, spawn specification and test
//! backends; `unix` implements the real Unix PTY backend using `libc`;
//! `window_material` defines the portable window background-material contract
//! and its pure resolver; platform adapters live under `unix`, `windows` and
//! `macos`. `unsafe` is forbidden everywhere except the Unix backend and the
//! Windows FFI adapter, where every block carries a `SAFETY` invariant.

#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

pub mod pty;
pub mod window_material;

#[cfg(unix)]
#[allow(unsafe_code)]
pub mod unix;

#[cfg(windows)]
#[allow(unsafe_code)]
pub mod windows;

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(target_os = "macos")]
pub use macos::window_material::{
    NATIVE_BACKEND_AVAILABLE as MACOS_NATIVE_MATERIAL_BACKEND_AVAILABLE, supports_native_vibrancy,
};
pub use pty::{
    ExitInfo, NullBackend, PtyBackend, PtyError, PtyHandle, PtySize, ReadOutcome, ReplayBackend,
    SpawnSpec, WriteOutcome,
};
#[cfg(unix)]
pub use unix::UnixBackend;
#[cfg(all(unix, not(target_os = "macos")))]
pub use unix::window_material::detect_from_env as detect_linux_material_from_env;
pub use window_material::{
    Compositor, HostPlatform, MaterialRequest, MaterialResolution, PlatformInfo,
    TransparencyFallback, WindowMaterial, apply_material, current_platform_info, resolve_material,
};
#[cfg(windows)]
pub use windows::window_material::{
    WindowsBackdropOptions, apply_material_with_options as apply_windows_material_with_options,
    set_immersive_dark_mode,
};
