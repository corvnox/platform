// SPDX-License-Identifier: GPL-3.0-or-later

//! Desktop compositor detection tests.

use super::super::hints::{HYPRLAND_HINT, KWIN_HINT, MUTTER_HINT, SWAY_HINT};
use super::fixtures::env;
use crate::unix::window_material::detect_from_env;
use crate::window_material::{Compositor, HostPlatform};

#[test]
fn detects_hyprland_and_marks_compositor_blur() {
    let info = detect_from_env(&env(&[
        ("HYPRLAND_INSTANCE_SIGNATURE", "wayland-1"),
        ("WAYLAND_DISPLAY", "wayland-1"),
    ]));
    assert_eq!(info.host, HostPlatform::Linux);
    assert_eq!(info.compositor, Compositor::Hyprland);
    assert!(info.compositor_blur);
    assert!(info.supports_transparent);
    assert!(info.supports_blur);
    assert!(!info.supports_acrylic);
    assert!(!info.supports_mica);
    assert!(!info.supports_vibrancy);
    assert!(!info.reduced_transparency);
    assert_eq!(info.hint, Some(HYPRLAND_HINT));
}

#[test]
fn detects_kwin_from_kde_session() {
    let info = detect_from_env(&env(&[
        ("KDE_FULL_SESSION", "true"),
        ("WAYLAND_DISPLAY", "wayland-0"),
    ]));
    assert_eq!(info.compositor, Compositor::KWin);
    assert!(info.compositor_blur);
    assert!(info.supports_blur);
    assert_eq!(info.hint, Some(KWIN_HINT));
}

#[test]
fn detects_gnome_mutter_without_blur() {
    let info = detect_from_env(&env(&[
        ("XDG_CURRENT_DESKTOP", "ubuntu:GNOME"),
        ("WAYLAND_DISPLAY", "wayland-0"),
    ]));
    assert_eq!(info.compositor, Compositor::Mutter);
    assert!(!info.compositor_blur);
    assert!(!info.supports_blur);
    assert!(info.supports_transparent);
    assert_eq!(info.hint, Some(MUTTER_HINT));
}

#[test]
fn detects_sway_without_blur() {
    let info = detect_from_env(&env(&[
        ("SWAYSOCK", "/run/user/1000/sway-ipc.sock"),
        ("WAYLAND_DISPLAY", "wayland-1"),
    ]));
    assert_eq!(info.compositor, Compositor::Sway);
    assert!(!info.compositor_blur);
    assert_eq!(info.hint, Some(SWAY_HINT));
}
