//! `prime-color` — Color space math: sRGB, Oklab, HSL, and perceptual mixing.
//!
//! All functions are pure (LOAD + COMPUTE only). No mutation, no side effects,
//! no hidden state. Same inputs always produce the same output.
//!
//! Colors are represented as bare `(f32, f32, f32)` tuples for simplicity and
//! FFI/WASM interop. No structs.
//!
//! # Color spaces
//! - **sRGB** — standard display color space, gamma-encoded, components in `[0, 1]`
//! - **Linear RGB** — gamma-decoded sRGB; linear light values used for math
//! - **Oklab** — perceptually uniform opponent color space by Björn Ottosson
//!   - `L` ∈ `[0, 1]` (lightness), `a` ∈ `[-0.5, 0.5]` (green↔red), `b` ∈ `[-0.5, 0.5]` (blue↔yellow)
//! - **HSL** — hue/saturation/lightness cylinder on sRGB
//!   - `h` ∈ `[0, 360)`, `s` ∈ `[0, 1]`, `l` ∈ `[0, 1]`

#![forbid(unsafe_code)]
#![expect(
    clippy::excessive_precision,
    reason = "the Oklab matrices are written as Björn Ottosson published them"
)]

mod contrast;
mod hsl;
mod hsv;
mod oklab;
mod palette;
mod srgb;
#[cfg(test)]
mod test_support;

pub use contrast::{contrast_ratio, luminance};
pub use hsl::{hsl_to_srgb, srgb_to_hsl};
pub use hsv::{hsv_to_srgb, srgb_to_hsv};
pub use oklab::{oklab_mix, oklab_to_srgb, srgb_to_oklab};
pub use palette::{palette_analogous, palette_complementary, palette_triadic};
pub use srgb::{linear_to_srgb, srgb_to_linear};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
