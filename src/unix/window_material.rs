// SPDX-License-Identifier: GPL-3.0-or-later

//! Linux compositor detection for window materials.
//!
//! Detection is a pure function over an injected environment map. On Wayland
//! the compositor owns blur, acrylic and vibrancy; this module never edits
//! compositor rules and never fakes blur. `compositor_blur` is true only for
//! compositors that manage blur themselves (Hyprland and KWin).
//!
//! Linux exposes no portable reduced-transparency signal through environment
//! variables, so [`detect_from_env`] always reports `reduced_transparency`
//! as `false`.

use std::collections::HashMap;

use crate::window_material::{
    Compositor, HostPlatform, MaterialRequest, MaterialResolution, PlatformInfo, resolve_material,
};

const HYPRLAND_HINT: &str =
    "Hyprland: add the `blur` window rule; inspect the window class with `hyprctl clients`";
const KWIN_HINT: &str = "KWin: enable the Blur desktop effect or a blur window rule";
const MUTTER_HINT: &str = "GNOME/Mutter: no per-window blur; use Solid or Transparent";
const SWAY_HINT: &str = "Sway: no native per-window blur; use Solid or Transparent";
const WAYLAND_HINT: &str =
    "Wayland: the compositor owns blur and effects; no portable per-window request";
const X11_HINT: &str = "X11: blur needs an optional compositor such as picom or compton";
const UNKNOWN_HINT: &str = "Linux: no supported compositor detected; using Solid";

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

/// Resolves the request without performing OS calls.
///
/// Blur and acrylic are managed by the compositor, so the Linux adapter is a
/// no-op that ignores `handle` and returns the pure resolution.
pub fn apply_material(
    _handle: isize,
    request: MaterialRequest,
    platform: PlatformInfo,
) -> MaterialResolution {
    resolve_material(request, platform)
}

fn hyprland(env: &HashMap<String, String>) -> bool {
    has_var(env, "HYPRLAND_INSTANCE_SIGNATURE") || desktop_matches(env, &["HYPRLAND"])
}

fn kde(env: &HashMap<String, String>) -> bool {
    has_var(env, "KDE_FULL_SESSION") || desktop_matches(env, &["KDE", "PLASMA", "KWIN"])
}

fn gnome(env: &HashMap<String, String>) -> bool {
    desktop_matches(env, &["GNOME", "UBUNTU", "MUTTER"])
}

fn sway(env: &HashMap<String, String>) -> bool {
    has_var(env, "SWAYSOCK") || desktop_matches(env, &["SWAY"])
}

fn wayland(env: &HashMap<String, String>) -> bool {
    has_var(env, "WAYLAND_DISPLAY") || session_is(env, "wayland")
}

fn x11(env: &HashMap<String, String>) -> bool {
    has_var(env, "DISPLAY") || session_is(env, "x11")
}

fn has_var(env: &HashMap<String, String>, key: &str) -> bool {
    env.get(key).is_some_and(|value| !value.trim().is_empty())
}

fn session_is(env: &HashMap<String, String>, kind: &str) -> bool {
    env.get("XDG_SESSION_TYPE")
        .is_some_and(|value| value.trim().eq_ignore_ascii_case(kind))
}

fn desktop_matches(env: &HashMap<String, String>, needles: &[&str]) -> bool {
    [
        "XDG_CURRENT_DESKTOP",
        "XDG_SESSION_DESKTOP",
        "DESKTOP_SESSION",
    ]
    .iter()
    .filter_map(|key| env.get(*key))
    .flat_map(|value| value.split(':'))
    .any(|part| {
        needles
            .iter()
            .any(|needle| part.trim().eq_ignore_ascii_case(needle))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window_material::{TransparencyFallback, WindowMaterial};

    fn env(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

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

    #[test]
    fn linux_never_claims_reduced_transparency() {
        for pairs in [
            &[("HYPRLAND_INSTANCE_SIGNATURE", "x")][..],
            &[("KDE_FULL_SESSION", "1")][..],
            &[("XDG_CURRENT_DESKTOP", "GNOME")][..],
            &[("DISPLAY", ":0")][..],
            &[][..],
        ] {
            assert!(!detect_from_env(&env(pairs)).reduced_transparency);
        }
    }

    #[test]
    fn apply_is_noop_and_uses_resolution() {
        let info = detect_from_env(&env(&[
            ("HYPRLAND_INSTANCE_SIGNATURE", "wayland-1"),
            ("WAYLAND_DISPLAY", "wayland-1"),
        ]));
        let request = MaterialRequest {
            requested: WindowMaterial::Mica,
            blur: true,
            respect_reduced_transparency: true,
            fallback: TransparencyFallback::Solid,
            prefer: None,
        };
        let expected = resolve_material(request, info);
        assert_eq!(apply_material(0, request, info), expected);
        assert_eq!(apply_material(42, request, info), expected);
        assert_eq!(expected.applied, WindowMaterial::Blur);
        assert!(expected.compositor_blur);
        assert_eq!(expected.fallback_reason, Some("generic-blur-fallback"));
        assert_eq!(expected.hint, Some(HYPRLAND_HINT));
    }

    #[test]
    fn current_info_uses_linux_host() {
        assert_eq!(detect().host, HostPlatform::Linux);
    }
}
