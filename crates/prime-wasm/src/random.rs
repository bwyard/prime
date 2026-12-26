//! What `prime-random` has, for JavaScript.

use crate::convert::{count, whole};
use wasm_bindgen::prelude::*;

/// Advance a Mulberry32 seed and return `[sample_0_to_1, next_seed]` as f64 (JS number).
/// Seed must stay below 2^32.
#[wasm_bindgen]
#[must_use]
pub fn prng_next(seed: f64) -> Box<[f64]> {
    let (v, next) = prime_random::prng_next(whole(seed));
    vec![f64::from(v), f64::from(next)].into_boxed_slice()
}

/// Sample uniform f32 in `[min, max)`. Returns `[value, next_seed]`.
#[wasm_bindgen]
#[must_use]
pub fn prng_range_f32(seed: f64, min: f32, max: f32) -> Box<[f64]> {
    let (v, next) = prime_random::prng_range_f32(whole(seed), min, max);
    vec![f64::from(v), f64::from(next)].into_boxed_slice()
}

/// Sample uniform integer in `[0, n)`. Returns `[index, next_seed]`.
#[wasm_bindgen]
#[must_use]
pub fn prng_range_usize(seed: f64, n: f64) -> Box<[f64]> {
    let (v, next) = prime_random::prng_range_usize(whole(seed), count(n));
    vec![v as f64, f64::from(next)].into_boxed_slice()
}

/// Bernoulli trial with probability `p`. Returns `[0 or 1, next_seed]`.
#[wasm_bindgen]
#[must_use]
pub fn prng_bool(seed: f64, p: f32) -> Box<[f64]> {
    let (v, next) = prime_random::prng_bool(whole(seed), p);
    vec![if v { 1.0 } else { 0.0 }, f64::from(next)].into_boxed_slice()
}

/// Advance PRNG with external entropy mixed in. Returns `[value, next_seed]`.
#[wasm_bindgen]
#[must_use]
pub fn prng_next_with_entropy(seed: f64, entropy: f64) -> Box<[f64]> {
    let (v, next) = prime_random::prng_next_with_entropy(whole(seed), whole(entropy));
    vec![f64::from(v), f64::from(next)].into_boxed_slice()
}

/// Box-Muller Gaussian sample N(0,1). Returns `[value, next_seed]`.
#[wasm_bindgen]
#[must_use]
pub fn prng_gaussian(seed: f64) -> Box<[f64]> {
    let (v, next) = prime_random::prng_gaussian(whole(seed));
    vec![f64::from(v), f64::from(next)].into_boxed_slice()
}

/// Box-Muller Gaussian pair. Returns `[z0, z1, next_seed]`.
#[wasm_bindgen]
#[must_use]
pub fn prng_gaussian_pair(seed: f64) -> Box<[f64]> {
    let (z0, z1, next) = prime_random::prng_gaussian_pair(whole(seed));
    vec![f64::from(z0), f64::from(z1), f64::from(next)].into_boxed_slice()
}

/// Exponential distribution sample. Returns `[value, next_seed]`.
#[wasm_bindgen]
#[must_use]
pub fn prng_exponential(seed: f64, lambda: f32) -> Box<[f64]> {
    let (v, next) = prime_random::prng_exponential(whole(seed), lambda);
    vec![f64::from(v), f64::from(next)].into_boxed_slice()
}

/// Uniform random point in disk. Returns `[x, y, next_seed]`.
#[wasm_bindgen]
#[must_use]
pub fn prng_disk_uniform(seed: f64, radius: f32) -> Box<[f64]> {
    let (x, y, next) = prime_random::prng_disk_uniform(whole(seed), radius);
    vec![f64::from(x), f64::from(y), f64::from(next)].into_boxed_slice()
}

/// Uniform random point in annulus. Returns `[x, y, next_seed]`.
#[wasm_bindgen]
#[must_use]
pub fn prng_annulus_uniform(seed: f64, r_inner: f32, r_outer: f32) -> Box<[f64]> {
    let (x, y, next) = prime_random::prng_annulus_uniform(whole(seed), r_inner, r_outer);
    vec![f64::from(x), f64::from(y), f64::from(next)].into_boxed_slice()
}

/// Van der Corput sequence value at index n in given base.
#[wasm_bindgen]
#[must_use]
pub fn van_der_corput(n: u32, base: u32) -> f32 {
    prime_random::van_der_corput(n, base)
}

/// 2D Halton sequence (bases 2, 3). Returns `[x, y]`.
#[wasm_bindgen]
#[must_use]
pub fn halton_2d(n: u32) -> Box<[f32]> {
    let (x, y) = prime_random::halton_2d(n);
    vec![x, y].into_boxed_slice()
}

/// 3D Halton sequence (bases 2, 3, 5). Returns `[x, y, z]`.
#[wasm_bindgen]
#[must_use]
pub fn halton_3d(n: u32) -> Box<[f32]> {
    let (x, y, z) = prime_random::halton_3d(n);
    vec![x, y, z].into_boxed_slice()
}

/// Poisson-disk 2D sampling. Returns flat `[x0, y0, x1, y1, ...]`.
#[wasm_bindgen]
#[must_use]
pub fn poisson_disk_2d(
    seed: f64,
    width: f32,
    height: f32,
    min_dist: f32,
    max_attempts: f64,
) -> Box<[f32]> {
    let (pts, _) =
        prime_random::poisson_disk_2d(whole(seed), width, height, min_dist, count(max_attempts));
    pts.into_iter()
        .flat_map(|(x, y)| [x, y])
        .collect::<Vec<f32>>()
        .into_boxed_slice()
}
