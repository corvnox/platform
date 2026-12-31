// SPDX-License-Identifier: GPL-3.0-or-later

//! User-facing hints for each detected Linux compositor.

pub(super) const HYPRLAND_HINT: &str =
    "Hyprland: add the `blur` window rule; inspect the window class with `hyprctl clients`";
pub(super) const KWIN_HINT: &str = "KWin: enable the Blur desktop effect or a blur window rule";
pub(super) const MUTTER_HINT: &str = "GNOME/Mutter: no per-window blur; use Solid or Transparent";
pub(super) const SWAY_HINT: &str = "Sway: no native per-window blur; use Solid or Transparent";
pub(super) const WAYLAND_HINT: &str =
    "Wayland: the compositor owns blur and effects; no portable per-window request";
pub(super) const X11_HINT: &str = "X11: blur needs an optional compositor such as picom or compton";
pub(super) const UNKNOWN_HINT: &str = "Linux: no supported compositor detected; using Solid";
