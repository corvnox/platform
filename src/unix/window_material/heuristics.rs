// SPDX-License-Identifier: GPL-3.0-or-later

//! Environment variable heuristics for Linux compositor detection.

use std::collections::HashMap;

pub(super) fn hyprland(env: &HashMap<String, String>) -> bool {
    has_var(env, "HYPRLAND_INSTANCE_SIGNATURE") || desktop_matches(env, &["HYPRLAND"])
}

pub(super) fn kde(env: &HashMap<String, String>) -> bool {
    has_var(env, "KDE_FULL_SESSION") || desktop_matches(env, &["KDE", "PLASMA", "KWIN"])
}

pub(super) fn gnome(env: &HashMap<String, String>) -> bool {
    desktop_matches(env, &["GNOME", "UBUNTU", "MUTTER"])
}

pub(super) fn sway(env: &HashMap<String, String>) -> bool {
    has_var(env, "SWAYSOCK") || desktop_matches(env, &["SWAY"])
}

pub(super) fn wayland(env: &HashMap<String, String>) -> bool {
    has_var(env, "WAYLAND_DISPLAY") || session_is(env, "wayland")
}

pub(super) fn x11(env: &HashMap<String, String>) -> bool {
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
