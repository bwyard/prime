//! What `prime-noise` has, for JavaScript.

use wasm_bindgen::prelude::*;

/// Smooth value noise at a 2-D point.
#[wasm_bindgen]
#[must_use]
pub fn value_noise_2d(x: f32, y: f32) -> f32 {
    prime_noise::value_noise_2d(x, y)
}

/// Classic Perlin gradient noise at a 2-D point.
#[wasm_bindgen]
#[must_use]
pub fn perlin_2d(x: f32, y: f32) -> f32 {
    prime_noise::perlin_2d(x, y)
}

/// Fractional Brownian Motion: layered octaves of Perlin noise.
#[wasm_bindgen]
#[must_use]
pub fn fbm_2d(x: f32, y: f32, octaves: u32, lacunarity: f32, gain: f32) -> f32 {
    prime_noise::fbm_2d(x, y, octaves, lacunarity, gain)
}

/// Worley (cellular) noise at a 2-D point.
#[wasm_bindgen]
#[must_use]
pub fn worley_2d(x: f32, y: f32, seed: u32) -> f32 {
    prime_noise::worley_2d(x, y, seed)
}

/// Smooth value noise at a 3-D point.
#[wasm_bindgen]
#[must_use]
pub fn value_noise_3d(x: f32, y: f32, z: f32) -> f32 {
    prime_noise::value_noise_3d(x, y, z)
}

/// Classic Perlin gradient noise at a 3-D point.
#[wasm_bindgen]
#[must_use]
pub fn perlin_3d(x: f32, y: f32, z: f32) -> f32 {
    prime_noise::perlin_3d(x, y, z)
}

/// Fractional Brownian Motion over 3-D Perlin noise.
#[wasm_bindgen]
#[must_use]
pub fn fbm_3d(x: f32, y: f32, z: f32, octaves: u32, lacunarity: f32, gain: f32) -> f32 {
    prime_noise::fbm_3d(x, y, z, octaves, lacunarity, gain)
}

/// Simplex noise at a 2-D point.
#[wasm_bindgen]
#[must_use]
pub fn simplex_2d(x: f32, y: f32) -> f32 {
    prime_noise::simplex_2d(x, y)
}

/// Simplex noise at a 3-D point.
#[wasm_bindgen]
#[must_use]
pub fn simplex_3d(x: f32, y: f32, z: f32) -> f32 {
    prime_noise::simplex_3d(x, y, z)
}

/// Domain-warped FBM in 2-D.
#[wasm_bindgen]
#[must_use]
pub fn domain_warp_2d(
    x: f32,
    y: f32,
    octaves: u32,
    lacunarity: f32,
    gain: f32,
    warp_scale: f32,
) -> f32 {
    prime_noise::domain_warp_2d(x, y, octaves, lacunarity, gain, warp_scale)
}

/// Domain-warped FBM in 3-D.
#[wasm_bindgen]
#[must_use]
pub fn domain_warp_3d(
    x: f32,
    y: f32,
    z: f32,
    octaves: u32,
    lacunarity: f32,
    gain: f32,
    warp_scale: f32,
) -> f32 {
    prime_noise::domain_warp_3d(x, y, z, octaves, lacunarity, gain, warp_scale)
}

/// 2D curl noise. Returns `[cx, cy]`.
#[wasm_bindgen]
#[must_use]
pub fn curl_2d(x: f32, y: f32, eps: f32) -> Box<[f32]> {
    let (cx, cy) = prime_noise::curl_2d(x, y, eps);
    vec![cx, cy].into_boxed_slice()
}

/// 3D curl noise. Returns `[cx, cy, cz]`.
#[wasm_bindgen]
#[must_use]
pub fn curl_3d(x: f32, y: f32, z: f32, eps: f32) -> Box<[f32]> {
    let (cx, cy, cz) = prime_noise::curl_3d(x, y, z, eps);
    vec![cx, cy, cz].into_boxed_slice()
}
