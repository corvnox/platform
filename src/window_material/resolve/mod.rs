// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure material resolution and per-OS apply dispatch.

mod algorithm;
mod apply;
mod fallback;

pub use algorithm::resolve_material;
pub use apply::apply_material;
