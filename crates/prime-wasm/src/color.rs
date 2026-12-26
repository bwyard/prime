//! What `prime-color` has, for JavaScript.

use wasm_bindgen::prelude::*;

/// Convert sRGB `[r, g, b]` (0-1 each) to Oklab `[L, a, b]`.
#[wasm_bindgen]
#[must_use]
pub fn srgb_to_oklab(r: f32, g: f32, b: f32) -> Box<[f32]> {
    let (l, a, b_) = prime_color::srgb_to_oklab(r, g, b);
    vec![l, a, b_].into_boxed_slice()
}

/// Convert Oklab `[L, a, b]` to sRGB `[r, g, b]`.
#[wasm_bindgen]
#[must_use]
pub fn oklab_to_srgb(l: f32, a: f32, b: f32) -> Box<[f32]> {
    let (r, g, b_) = prime_color::oklab_to_srgb(l, a, b);
    vec![r, g, b_].into_boxed_slice()
}

/// Convert sRGB to linear RGB (gamma decode).
#[wasm_bindgen]
#[must_use]
pub fn srgb_to_linear(r: f32, g: f32, b: f32) -> Box<[f32]> {
    let (lr, lg, lb) = prime_color::srgb_to_linear(r, g, b);
    vec![lr, lg, lb].into_boxed_slice()
}

/// Convert linear RGB to sRGB (gamma encode).
#[wasm_bindgen]
#[must_use]
pub fn linear_to_srgb(r: f32, g: f32, b: f32) -> Box<[f32]> {
    let (sr, sg, sb) = prime_color::linear_to_srgb(r, g, b);
    vec![sr, sg, sb].into_boxed_slice()
}

/// Convert HSL `[h, s, l]` to sRGB `[r, g, b]`.
#[wasm_bindgen]
#[must_use]
pub fn hsl_to_srgb(h: f32, s: f32, l: f32) -> Box<[f32]> {
    let (r, g, b) = prime_color::hsl_to_srgb(h, s, l);
    vec![r, g, b].into_boxed_slice()
}

/// Convert sRGB to HSL.
#[wasm_bindgen]
#[must_use]
pub fn srgb_to_hsl(r: f32, g: f32, b: f32) -> Box<[f32]> {
    let (h, s, l) = prime_color::srgb_to_hsl(r, g, b);
    vec![h, s, l].into_boxed_slice()
}

/// Oklab perceptual interpolation between two sRGB colors. Returns interpolated sRGB `[r, g, b]`.
#[wasm_bindgen]
#[must_use]
pub fn oklab_mix(r0: f32, g0: f32, b0: f32, r1: f32, g1: f32, b1: f32, t: f32) -> Box<[f32]> {
    let (r, g, b) = prime_color::oklab_mix(r0, g0, b0, r1, g1, b1, t);
    vec![r, g, b].into_boxed_slice()
}

/// Convert sRGB to HSV. Returns `[h, s, v]`.
#[wasm_bindgen]
#[must_use]
pub fn srgb_to_hsv(r: f32, g: f32, b: f32) -> Box<[f32]> {
    let (h, s, v) = prime_color::srgb_to_hsv(r, g, b);
    vec![h, s, v].into_boxed_slice()
}

/// Convert HSV to sRGB. Returns `[r, g, b]`.
#[wasm_bindgen]
#[must_use]
pub fn hsv_to_srgb(h: f32, s: f32, v: f32) -> Box<[f32]> {
    let (r, g, b) = prime_color::hsv_to_srgb(h, s, v);
    vec![r, g, b].into_boxed_slice()
}

/// Relative luminance of an sRGB color (BT.709 coefficients).
#[wasm_bindgen]
#[must_use]
pub fn luminance(r: f32, g: f32, b: f32) -> f32 {
    prime_color::luminance(r, g, b)
}

/// WCAG contrast ratio between two sRGB colors.
#[wasm_bindgen]
#[must_use]
pub fn contrast_ratio(r0: f32, g0: f32, b0: f32, r1: f32, g1: f32, b1: f32) -> f32 {
    prime_color::contrast_ratio(r0, g0, b0, r1, g1, b1)
}

/// Complementary color in HSL space. Returns `[r, g, b]`.
#[wasm_bindgen]
#[must_use]
pub fn palette_complementary(r: f32, g: f32, b: f32) -> Box<[f32]> {
    let (cr, cg, cb) = prime_color::palette_complementary(r, g, b);
    vec![cr, cg, cb].into_boxed_slice()
}

/// Triadic palette. Returns `[r1, g1, b1, r2, g2, b2]`.
#[wasm_bindgen]
#[must_use]
pub fn palette_triadic(r: f32, g: f32, b: f32) -> Box<[f32]> {
    let ((r1, g1, b1), (r2, g2, b2)) = prime_color::palette_triadic(r, g, b);
    vec![r1, g1, b1, r2, g2, b2].into_boxed_slice()
}

/// Analogous palette. Returns `[r1, g1, b1, r2, g2, b2]`.
#[wasm_bindgen]
#[must_use]
pub fn palette_analogous(r: f32, g: f32, b: f32) -> Box<[f32]> {
    let ((r1, g1, b1), (r2, g2, b2)) = prime_color::palette_analogous(r, g, b);
    vec![r1, g1, b1, r2, g2, b2].into_boxed_slice()
}
