// SPDX-License-Identifier: GPL-3.0-or-later

//! Session and fallback detection tests.

use super::super::hints::{UNKNOWN_HINT, WAYLAND_HINT, X11_HINT};
use super::fixtures::env;
use crate::unix::window_material::detect_from_env;
use crate::window_material::Compositor;

#[test]
fn detects_generic_wayland() {
    let info = detect_from_env(&env(&[("WAYLAND_DISPLAY", "wayland-1")]));
    assert_eq!(info.compositor, Compositor::WaylandGeneric);
    assert!(!info.compositor_blur);
    assert!(!info.supports_blur);
    assert!(info.supports_transparent);
    assert_eq!(info.hint, Some(WAYLAND_HINT));
}

#[test]
fn detects_generic_wayland_from_session_type() {
    let info = detect_from_env(&env(&[("XDG_SESSION_TYPE", "wayland")]));
    assert_eq!(info.compositor, Compositor::WaylandGeneric);
}

#[test]
fn detects_x11_without_blur() {
    let info = detect_from_env(&env(&[("DISPLAY", ":0")]));
    assert_eq!(info.compositor, Compositor::X11);
    assert!(!info.compositor_blur);
    assert!(!info.supports_blur);
    assert!(info.supports_transparent);
    assert_eq!(info.hint, Some(X11_HINT));
}

#[test]
fn empty_environment_is_solid_only() {
    let info = detect_from_env(&env(&[]));
    assert_eq!(info.compositor, Compositor::Unknown);
    assert!(!info.supports_transparent);
    assert!(!info.supports_blur);
    assert!(!info.supports_acrylic);
    assert!(!info.supports_mica);
    assert!(!info.supports_vibrancy);
    assert!(!info.compositor_blur);
    assert!(!info.reduced_transparency);
    assert_eq!(info.hint, Some(UNKNOWN_HINT));
}

#[test]
fn hyprland_wins_over_other_desktop_markers() {
    let info = detect_from_env(&env(&[
        ("HYPRLAND_INSTANCE_SIGNATURE", "wayland-2"),
        ("KDE_FULL_SESSION", "true"),
        ("XDG_CURRENT_DESKTOP", "GNOME"),
    ]));
    assert_eq!(info.compositor, Compositor::Hyprland);
}
