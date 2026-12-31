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

mod apply;
mod detect;
mod heuristics;
mod hints;

#[cfg(test)]
mod tests;

pub use apply::apply_material;
pub use detect::{detect, detect_from_env};
