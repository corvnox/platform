// SPDX-License-Identifier: GPL-3.0-or-later

//! Platform capability description consumed by [`super::resolve_material`].

mod capabilities;
mod compositor;
mod detect;
mod host;
mod info;

pub use compositor::Compositor;
pub use detect::current_platform_info;
pub use host::HostPlatform;
pub use info::PlatformInfo;
