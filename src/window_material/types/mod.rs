// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure material request and resolution data types.

mod fallback;
mod material;
mod request;
mod resolution;

pub use fallback::TransparencyFallback;
pub use material::WindowMaterial;
pub use request::MaterialRequest;
pub use resolution::MaterialResolution;
