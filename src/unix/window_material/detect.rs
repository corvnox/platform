// SPDX-License-Identifier: GPL-3.0-or-later

//! Linux compositor detection from environment maps.

use std::collections::HashMap;

use crate::window_material::{Compositor, HostPlatform, PlatformInfo};

use super::heuristics::{gnome, hyprland, kde, sway, wayland, x11};
use super::hints::{
    HYPRLAND_HINT, KWIN_HINT, MUTTER_HINT, SWAY_HINT, UNKNOWN_HINT, WAYLAND_HINT, X11_HINT,
};

/// Infers Linux window-material capabilities from an environment map.
pub fn detect_from_env(env: &HashMap<String, String>) -> PlatformInfo {
    if hyprland(env) {
        linux_info(Compositor::Hyprland, true, true, true, HYPRLAND_HINT)
    } else if kde(env) {
        linux_info(Compositor::KWin, true, true, true, KWIN_HINT)
    } else if gnome(env) {
        linux_info(Compositor::Mutter, false, true, false, MUTTER_HINT)
    } else if sway(env) {
        linux_info(Compositor::Sway, false, true, false, SWAY_HINT)
    } else if wayland(env) {
        linux_info(Compositor::WaylandGeneric, false, true, false, WAYLAND_HINT)
    } else if x11(env) {
        linux_info(Compositor::X11, false, true, false, X11_HINT)
    } else {
        linux_info(Compositor::Unknown, false, false, false, UNKNOWN_HINT)
    }
}

fn linux_info(
    compositor: Compositor,
    compositor_blur: bool,
    supports_transparent: bool,
    supports_blur: bool,
    hint: &'static str,
) -> PlatformInfo {
    PlatformInfo {
        host: HostPlatform::Linux,
        compositor,
        compositor_blur,
        supports_transparent,
        supports_blur,
        supports_acrylic: false,
        supports_mica: false,
        supports_vibrancy: false,
        reduced_transparency: false,
        hint: Some(hint),
    }
}

/// Infers Linux window-material capabilities from the process environment.
pub fn detect() -> PlatformInfo {
    let env: HashMap<String, String> = std::env::vars().collect();
    detect_from_env(&env)
}
