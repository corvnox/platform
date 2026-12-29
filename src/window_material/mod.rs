// SPDX-License-Identifier: GPL-3.0-or-later

//! Portable window background-material contracts.
//!
//! Everything in this module is pure data and pure functions; no OS calls and
//! no `unsafe` live here. Platform detection feeds a [`PlatformInfo`] and the
//! OS adapter applies the returned [`MaterialResolution`] through
//! [`apply_material`].

mod platform;
mod resolve;
mod types;

#[cfg(test)]
mod tests;

pub use platform::{Compositor, HostPlatform, PlatformInfo, current_platform_info};
pub use resolve::{apply_material, resolve_material};
pub use types::{MaterialRequest, MaterialResolution, TransparencyFallback, WindowMaterial};
