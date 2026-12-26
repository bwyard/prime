//! What `prime-diffusion` has, for JavaScript.

use wasm_bindgen::prelude::*;

/// Ornstein-Uhlenbeck step with caller-supplied noise.
#[wasm_bindgen]
#[must_use]
pub fn ou_step(x: f32, mu: f32, theta: f32, sigma: f32, dt: f32, w: f32) -> f32 {
    prime_diffusion::ou_step(x, mu, theta, sigma, dt, w)
}

/// Geometric Brownian motion step with caller-supplied noise.
#[wasm_bindgen]
#[must_use]
pub fn gbm_step(x: f32, mu: f32, sigma: f32, dt: f32, w: f32) -> f32 {
    prime_diffusion::gbm_step(x, mu, sigma, dt, w)
}
