//! `prime-wasm` — WebAssembly bindings for the prime math library.
//!
//! Wraps many of the functions of the prime crates with `#[wasm_bindgen]` so they
//! can be called from JavaScript/TypeScript. Functions that take other functions,
//! such as `rk4_step` and `render`, are not among them, and neither are some others.
//!
//! # Type mapping conventions
//!
//! | Rust type              | WASM/JS type                         |
//! |------------------------|--------------------------------------|
//! | `f32`                  | `number`                             |
//! | `(f32, f32)`           | `Float32Array` of length 2           |
//! | `(f32, f32, f32)`      | `Float32Array` of length 3           |
//! | `(f32, f32, f32, f32)` | `Float32Array` of length 4           |
//! | `Box<[f32]>`           | `Float32Array`                       |
//! | `Box<[f64]>`           | `Float64Array`                       |
//!
//! Tuple-valued functions return `Box<[f32]>` (maps to `Float32Array`).
//! Voronoi functions that take `&[(f32,f32)]` accept flat `&[f32]`.

#![forbid(unsafe_code)]
#![expect(
    clippy::too_many_arguments,
    reason = "points and colors arrive as separate numbers"
)]

use wasm_bindgen::prelude::*;

/// A whole number from JavaScript, where every number is a float.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "saturates, and callers pass whole numbers that fit"
)]
fn whole(number: f64) -> u32 {
    number as u32
}

/// Like [`whole`], for lengths and counts.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "saturates, and callers pass whole numbers that fit"
)]
fn count(number: f64) -> usize {
    number as usize
}

// ---------------------------------------------------------------------------
// prime-noise
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// prime-interp
// ---------------------------------------------------------------------------

/// Linear interpolation between `a` and `b`.
#[wasm_bindgen]
#[must_use]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    prime_interp::lerp(a, b, t)
}

/// Inverse lerp — the t that produces `v` between `a` and `b`.
#[wasm_bindgen]
#[must_use]
pub fn inv_lerp(a: f32, b: f32, v: f32) -> f32 {
    prime_interp::inv_lerp(a, b, v)
}

/// Remap a value from one range to another.
#[wasm_bindgen]
#[must_use]
pub fn remap(value: f32, in_min: f32, in_max: f32, out_min: f32, out_max: f32) -> f32 {
    prime_interp::remap(value, in_min, in_max, out_min, out_max)
}
/// Smoothstep over [0, 1]. Convenience alias for smoothstep(0, 1, t).
#[wasm_bindgen]
#[must_use]
pub fn smoothstep(t: f32) -> f32 {
    prime_interp::smoothstep(0.0, 1.0, t)
}
/// Smootherstep over [0, 1]. Convenience alias for smootherstep(0, 1, t).
#[wasm_bindgen]
#[must_use]
pub fn smootherstep(t: f32) -> f32 {
    prime_interp::smootherstep(0.0, 1.0, t)
}
/// Smoothstep with explicit edge range.
#[wasm_bindgen]
#[must_use]
pub fn smoothstep_range(edge0: f32, edge1: f32, x: f32) -> f32 {
    prime_interp::smoothstep(edge0, edge1, x)
}
/// Smootherstep with explicit edge range.
#[wasm_bindgen]
#[must_use]
pub fn smootherstep_range(edge0: f32, edge1: f32, x: f32) -> f32 {
    prime_interp::smootherstep(edge0, edge1, x)
}

/// Keep a value between `min` and `max`.
#[wasm_bindgen]
#[must_use]
pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
    value.clamp(min, max)
}

/// Quadratic ease-in. t² — accelerates from zero.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_quad(t: f32) -> f32 {
    prime_interp::ease_in_quad(t)
}

/// Quadratic ease-out. 1−(1−t)² — decelerates to zero.
#[wasm_bindgen]
#[must_use]
pub fn ease_out_quad(t: f32) -> f32 {
    prime_interp::ease_out_quad(t)
}

/// Quadratic ease-in-out. S-curve with quadratic segments.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_out_quad(t: f32) -> f32 {
    prime_interp::ease_in_out_quad(t)
}

/// Cubic ease-in. t³
#[wasm_bindgen]
#[must_use]
pub fn ease_in_cubic(t: f32) -> f32 {
    prime_interp::ease_in_cubic(t)
}

/// Cubic ease-out. 1−(1−t)³
#[wasm_bindgen]
#[must_use]
pub fn ease_out_cubic(t: f32) -> f32 {
    prime_interp::ease_out_cubic(t)
}

/// Cubic ease-in-out.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_out_cubic(t: f32) -> f32 {
    prime_interp::ease_in_out_cubic(t)
}

/// Quartic ease-in. t⁴
#[wasm_bindgen]
#[must_use]
pub fn ease_in_quart(t: f32) -> f32 {
    prime_interp::ease_in_quart(t)
}

/// Quartic ease-out. 1−(1−t)⁴
#[wasm_bindgen]
#[must_use]
pub fn ease_out_quart(t: f32) -> f32 {
    prime_interp::ease_out_quart(t)
}

/// Quartic ease-in-out.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_out_quart(t: f32) -> f32 {
    prime_interp::ease_in_out_quart(t)
}

/// Quintic ease-in. t⁵
#[wasm_bindgen]
#[must_use]
pub fn ease_in_quint(t: f32) -> f32 {
    prime_interp::ease_in_quint(t)
}

/// Quintic ease-out. 1−(1−t)⁵
#[wasm_bindgen]
#[must_use]
pub fn ease_out_quint(t: f32) -> f32 {
    prime_interp::ease_out_quint(t)
}

/// Quintic ease-in-out.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_out_quint(t: f32) -> f32 {
    prime_interp::ease_in_out_quint(t)
}

/// Sine ease-in.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_sine(t: f32) -> f32 {
    prime_interp::ease_in_sine(t)
}

/// Sine ease-out.
#[wasm_bindgen]
#[must_use]
pub fn ease_out_sine(t: f32) -> f32 {
    prime_interp::ease_out_sine(t)
}

/// Sine ease-in-out.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_out_sine(t: f32) -> f32 {
    prime_interp::ease_in_out_sine(t)
}

/// Exponential ease-in.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_expo(t: f32) -> f32 {
    prime_interp::ease_in_expo(t)
}

/// Exponential ease-out.
#[wasm_bindgen]
#[must_use]
pub fn ease_out_expo(t: f32) -> f32 {
    prime_interp::ease_out_expo(t)
}

/// Exponential ease-in-out.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_out_expo(t: f32) -> f32 {
    prime_interp::ease_in_out_expo(t)
}

/// Circular ease-in. Based on quarter circle arc.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_circ(t: f32) -> f32 {
    prime_interp::ease_in_circ(t)
}

/// Circular ease-out.
#[wasm_bindgen]
#[must_use]
pub fn ease_out_circ(t: f32) -> f32 {
    prime_interp::ease_out_circ(t)
}

/// Circular ease-in-out.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_out_circ(t: f32) -> f32 {
    prime_interp::ease_in_out_circ(t)
}

/// Elastic ease-in — spring past zero then snap to target.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_elastic(t: f32) -> f32 {
    prime_interp::ease_in_elastic(t)
}

/// Elastic ease-out — overshoot then settle.
#[wasm_bindgen]
#[must_use]
pub fn ease_out_elastic(t: f32) -> f32 {
    prime_interp::ease_out_elastic(t)
}

/// Elastic ease-in-out.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_out_elastic(t: f32) -> f32 {
    prime_interp::ease_in_out_elastic(t)
}

/// Bounce ease-in — bounces at the start.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_bounce(t: f32) -> f32 {
    prime_interp::ease_in_bounce(t)
}

/// Bounce ease-out — bounces at the end, settling to target.
#[wasm_bindgen]
#[must_use]
pub fn ease_out_bounce(t: f32) -> f32 {
    prime_interp::ease_out_bounce(t)
}

/// Bounce ease-in-out.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_out_bounce(t: f32) -> f32 {
    prime_interp::ease_in_out_bounce(t)
}

/// Ease in with overshoot (back). `s = 1.70158`.
#[wasm_bindgen]
#[must_use]
pub fn ease_in_back(t: f32) -> f32 {
    prime_interp::ease_in_back(t)
}

/// Ease out with overshoot (back). `s = 1.70158`.
#[wasm_bindgen]
#[must_use]
pub fn ease_out_back(t: f32) -> f32 {
    prime_interp::ease_out_back(t)
}

/// Lerp with t clamped to [0, 1].
#[wasm_bindgen]
#[must_use]
pub fn lerp_clamped(a: f32, b: f32, t: f32) -> f32 {
    prime_interp::lerp_clamped(a, b, t)
}

/// Repeat: wraps t into [0, length).
#[wasm_bindgen]
#[must_use]
pub fn repeat(t: f32, length: f32) -> f32 {
    prime_interp::repeat(t, length)
}

/// Ping-pong: t bounces between 0 and length.
#[wasm_bindgen]
#[must_use]
pub fn pingpong(t: f32, length: f32) -> f32 {
    prime_interp::pingpong(t, length)
}

// ---------------------------------------------------------------------------
// prime-color  (Oklab, sRGB, HSL)
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// prime-sdf
// ---------------------------------------------------------------------------

/// Sphere SDF. `p` and `center` are world-space coords.
#[wasm_bindgen]
#[must_use]
pub fn sdf_sphere(px: f32, py: f32, pz: f32, cx: f32, cy: f32, cz: f32, radius: f32) -> f32 {
    prime_sdf::sphere(
        glam::Vec3::new(px, py, pz),
        glam::Vec3::new(cx, cy, cz),
        radius,
    )
}

/// Axis-aligned box SDF. `half_extents` is half-size on each axis.
#[wasm_bindgen]
#[must_use]
pub fn sdf_box(
    px: f32,
    py: f32,
    pz: f32,
    cx: f32,
    cy: f32,
    cz: f32,
    hx: f32,
    hy: f32,
    hz: f32,
) -> f32 {
    prime_sdf::box_3d(
        glam::Vec3::new(px, py, pz),
        glam::Vec3::new(cx, cy, cz),
        glam::Vec3::new(hx, hy, hz),
    )
}

/// Torus SDF. `major` = ring radius, `minor` = tube radius.
#[wasm_bindgen]
#[must_use]
pub fn sdf_torus(
    px: f32,
    py: f32,
    pz: f32,
    cx: f32,
    cy: f32,
    cz: f32,
    major: f32,
    minor: f32,
) -> f32 {
    prime_sdf::torus(
        glam::Vec3::new(px, py, pz),
        glam::Vec3::new(cx, cy, cz),
        major,
        minor,
    )
}

/// Capsule SDF. `a` and `b` are endpoint centers.
#[wasm_bindgen]
#[must_use]
pub fn sdf_capsule(
    px: f32,
    py: f32,
    pz: f32,
    ax: f32,
    ay: f32,
    az: f32,
    bx: f32,
    by: f32,
    bz: f32,
    r: f32,
) -> f32 {
    prime_sdf::capsule_3d(
        glam::Vec3::new(px, py, pz),
        glam::Vec3::new(ax, ay, az),
        glam::Vec3::new(bx, by, bz),
        r,
    )
}

/// Plane SDF. `normal` must be unit length.
#[wasm_bindgen]
#[must_use]
pub fn sdf_plane(px: f32, py: f32, pz: f32, nx: f32, ny: f32, nz: f32, offset: f32) -> f32 {
    prime_sdf::plane(
        glam::Vec3::new(px, py, pz),
        glam::Vec3::new(nx, ny, nz),
        offset,
    )
}

/// Boolean union of two SDF values.
#[wasm_bindgen]
#[must_use]
pub fn sdf_union(a: f32, b: f32) -> f32 {
    prime_sdf::union(a, b)
}

/// Subtract shape 2 from shape 1.
#[wasm_bindgen]
#[must_use]
pub fn sdf_subtract(a: f32, b: f32) -> f32 {
    prime_sdf::subtract(a, b)
}

/// Boolean intersection of two SDF values.
#[wasm_bindgen]
#[must_use]
pub fn sdf_intersection(a: f32, b: f32) -> f32 {
    prime_sdf::intersection(a, b)
}

/// Smooth union of two SDF values (polynomial smooth min).
#[wasm_bindgen]
#[must_use]
pub fn sdf_smooth_union(a: f32, b: f32, k: f32) -> f32 {
    prime_sdf::smooth_union(a, b, k)
}

/// Smooth subtraction of d2 from d1.
#[wasm_bindgen]
#[must_use]
pub fn sdf_smooth_subtract(a: f32, b: f32, k: f32) -> f32 {
    prime_sdf::smooth_subtract(a, b, k)
}

/// Smooth intersection of two SDF values.
#[wasm_bindgen]
#[must_use]
pub fn sdf_smooth_intersection(a: f32, b: f32, k: f32) -> f32 {
    prime_sdf::smooth_intersection(a, b, k)
}

// ---------------------------------------------------------------------------
// prime-signal
// ---------------------------------------------------------------------------

/// Smoothdamp step. Returns `[new_value, new_velocity]`.
#[wasm_bindgen]
#[must_use]
pub fn smoothdamp(
    current: f32,
    target: f32,
    velocity: f32,
    smooth_time: f32,
    delta_time: f32,
) -> Box<[f32]> {
    let (v, vel) = prime_signal::smoothdamp(current, target, velocity, smooth_time, delta_time);
    vec![v, vel].into_boxed_slice()
}

/// Spring step. Returns `[new_value, new_velocity]`.
#[wasm_bindgen]
#[must_use]
pub fn spring(
    value: f32,
    velocity: f32,
    target: f32,
    stiffness: f32,
    damping: f32,
    dt: f32,
) -> Box<[f32]> {
    let (v, vel) = prime_signal::spring(value, velocity, target, stiffness, damping, dt);
    vec![v, vel].into_boxed_slice()
}

/// Smoothdamp Vec2 step. Returns `[new_x, new_y, new_vel_x, new_vel_y]`.
#[wasm_bindgen]
#[must_use]
pub fn smoothdamp_vec2(
    cx: f32,
    cy: f32,
    tx: f32,
    ty: f32,
    vx: f32,
    vy: f32,
    smooth_time: f32,
    dt: f32,
) -> Box<[f32]> {
    let (pos, vel) = prime_signal::smoothdamp_vec2(
        glam::Vec2::new(cx, cy),
        glam::Vec2::new(tx, ty),
        glam::Vec2::new(vx, vy),
        smooth_time,
        dt,
    );
    vec![pos.x, pos.y, vel.x, vel.y].into_boxed_slice()
}

/// Smoothdamp Vec3 step. Returns `[new_x, new_y, new_z, new_vel_x, new_vel_y, new_vel_z]`.
#[wasm_bindgen]
#[must_use]
pub fn smoothdamp_vec3(
    cx: f32,
    cy: f32,
    cz: f32,
    tx: f32,
    ty: f32,
    tz: f32,
    vx: f32,
    vy: f32,
    vz: f32,
    smooth_time: f32,
    dt: f32,
) -> Box<[f32]> {
    let (pos, vel) = prime_signal::smoothdamp_vec3(
        glam::Vec3::new(cx, cy, cz),
        glam::Vec3::new(tx, ty, tz),
        glam::Vec3::new(vx, vy, vz),
        smooth_time,
        dt,
    );
    vec![pos.x, pos.y, pos.z, vel.x, vel.y, vel.z].into_boxed_slice()
}

/// Spring Vec2 step. Returns `[new_x, new_y, new_vel_x, new_vel_y]`.
#[wasm_bindgen]
#[must_use]
pub fn spring_vec2(
    px: f32,
    py: f32,
    vx: f32,
    vy: f32,
    tx: f32,
    ty: f32,
    stiffness: f32,
    damping: f32,
    dt: f32,
) -> Box<[f32]> {
    let (pos, vel) = prime_signal::spring_vec2(
        glam::Vec2::new(px, py),
        glam::Vec2::new(vx, vy),
        glam::Vec2::new(tx, ty),
        stiffness,
        damping,
        dt,
    );
    vec![pos.x, pos.y, vel.x, vel.y].into_boxed_slice()
}

/// Spring Vec3 step. Returns `[new_x, new_y, new_z, new_vel_x, new_vel_y, new_vel_z]`.
#[wasm_bindgen]
#[must_use]
pub fn spring_vec3(
    px: f32,
    py: f32,
    pz: f32,
    vx: f32,
    vy: f32,
    vz: f32,
    tx: f32,
    ty: f32,
    tz: f32,
    stiffness: f32,
    damping: f32,
    dt: f32,
) -> Box<[f32]> {
    let (pos, vel) = prime_signal::spring_vec3(
        glam::Vec3::new(px, py, pz),
        glam::Vec3::new(vx, vy, vz),
        glam::Vec3::new(tx, ty, tz),
        stiffness,
        damping,
        dt,
    );
    vec![pos.x, pos.y, pos.z, vel.x, vel.y, vel.z].into_boxed_slice()
}

/// One-pole low-pass filter. Returns new filtered value.
/// `time_constant` controls response speed in seconds.
#[wasm_bindgen]
#[must_use]
pub fn low_pass(previous: f32, input: f32, time_constant: f32, dt: f32) -> f32 {
    prime_signal::low_pass(previous, input, time_constant, dt)
}

/// Deadzone + curve. `curve` = 1.0 for linear remapping past the deadzone.
#[wasm_bindgen]
#[must_use]
pub fn deadzone(value: f32, deadzone_size: f32, curve: f32) -> f32 {
    prime_signal::deadzone(value, deadzone_size, curve)
}

// ---------------------------------------------------------------------------
// prime-random
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// prime-osc
// ---------------------------------------------------------------------------

/// Sine wave at normalised phase.
#[wasm_bindgen]
#[must_use]
pub fn lfo_sine(phase: f32) -> f32 {
    prime_osc::lfo_sine(phase)
}

/// Triangle wave at normalised phase. Phase-aligned with lfo_sine (peak at 0.25).
#[wasm_bindgen]
#[must_use]
pub fn lfo_triangle(phase: f32) -> f32 {
    prime_osc::lfo_triangle(phase)
}

/// Sawtooth wave at normalised phase (rising).
#[wasm_bindgen]
#[must_use]
pub fn lfo_sawtooth(phase: f32) -> f32 {
    prime_osc::lfo_sawtooth(phase)
}

/// Cosine LFO. `phase` in [0, 1] maps to one full cycle.
#[wasm_bindgen]
#[must_use]
pub fn lfo_cosine(phase: f32) -> f32 {
    prime_osc::lfo_cosine(phase)
}
/// Square LFO with pulse width [0, 1]. Use 0.5 for 50% duty cycle.
#[wasm_bindgen]
#[must_use]
pub fn lfo_square(phase: f32, width: f32) -> f32 {
    prime_osc::lfo_square(phase, width)
}

/// ADSR envelope step.
///
/// State is packed as `[stage, value, elapsed]` where stage is:
/// 0 = Done, 1 = Attack, 2 = Decay, 3 = Sustain, 4 = Release.
///
/// Returns `[level, new_stage, new_value, new_elapsed]`.
#[wasm_bindgen]
#[must_use]
pub fn adsr_step(
    stage: u32,
    state_value: f32,
    elapsed: f32,
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    gate: bool,
    dt: f32,
) -> Box<[f32]> {
    use prime_osc::{AdsrParams, AdsrStage, AdsrState};
    let adsr_stage = match stage {
        1 => AdsrStage::Attack,
        2 => AdsrStage::Decay,
        3 => AdsrStage::Sustain,
        4 => AdsrStage::Release,
        _ => AdsrStage::Done,
    };
    let state = AdsrState {
        stage: adsr_stage,
        value: state_value,
        elapsed,
    };
    let params = AdsrParams {
        attack,
        decay,
        sustain,
        release,
    };
    let (level, new_state) = prime_osc::adsr_step(state, &params, gate, dt);
    let new_stage = match new_state.stage {
        AdsrStage::Attack => 1.0_f32,
        AdsrStage::Decay => 2.0,
        AdsrStage::Sustain => 3.0,
        AdsrStage::Release => 4.0,
        AdsrStage::Done => 0.0,
    };
    vec![level, new_stage, new_state.value, new_state.elapsed].into_boxed_slice()
}

// ---------------------------------------------------------------------------
// prime-splines
// ---------------------------------------------------------------------------

/// Quadratic Bezier interpolation (3 control points).
#[wasm_bindgen]
#[must_use]
pub fn bezier_quadratic(t: f32, p0: f32, p1: f32, p2: f32) -> f32 {
    prime_splines::bezier_quadratic(t, p0, p1, p2)
}

/// Cubic Bezier interpolation (4 control points).
#[wasm_bindgen]
#[must_use]
pub fn bezier_cubic(t: f32, p0: f32, p1: f32, p2: f32, p3: f32) -> f32 {
    prime_splines::bezier_cubic(t, p0, p1, p2, p3)
}

/// Cubic Hermite interpolation: endpoints and tangents.
#[wasm_bindgen]
#[must_use]
pub fn hermite(t: f32, p0: f32, m0: f32, p1: f32, m1: f32) -> f32 {
    prime_splines::hermite(t, p0, m0, p1, m1)
}

/// Uniform Catmull-Rom spline segment.
#[wasm_bindgen]
#[must_use]
pub fn catmull_rom(t: f32, p0: f32, p1: f32, p2: f32, p3: f32) -> f32 {
    prime_splines::catmull_rom(t, p0, p1, p2, p3)
}

/// Uniform cubic B-spline segment.
#[wasm_bindgen]
#[must_use]
pub fn b_spline_cubic(t: f32, p0: f32, p1: f32, p2: f32, p3: f32) -> f32 {
    prime_splines::b_spline_cubic(t, p0, p1, p2, p3)
}

/// Approximate arc length of a cubic Bezier curve (scalar). Uses Gauss-Legendre quadrature.
#[wasm_bindgen]
#[must_use]
pub fn bezier_cubic_arc_length(p0: f32, p1: f32, p2: f32, p3: f32, steps: u32) -> f32 {
    prime_splines::bezier_cubic_arc_length(p0, p1, p2, p3, steps as usize)
}

/// Slerp for unit quaternions `(x, y, z, w)`. Returns `[x, y, z, w]`.
#[wasm_bindgen]
#[must_use]
pub fn slerp(
    t: f32,
    q0x: f32,
    q0y: f32,
    q0z: f32,
    q0w: f32,
    q1x: f32,
    q1y: f32,
    q1z: f32,
    q1w: f32,
) -> Box<[f32]> {
    let (rx, ry, rz, rw) = prime_splines::slerp(t, (q0x, q0y, q0z, q0w), (q1x, q1y, q1z, q1w));
    vec![rx, ry, rz, rw].into_boxed_slice()
}

// ---------------------------------------------------------------------------
// prime-dynamics
// ---------------------------------------------------------------------------

/// Lorenz step. Returns `[x, y, z]`.
#[wasm_bindgen]
#[must_use]
pub fn lorenz_step(x: f32, y: f32, z: f32, sigma: f32, rho: f32, beta: f32, dt: f32) -> Box<[f32]> {
    let (x1, y1, z1) = prime_dynamics::lorenz_step((x, y, z), sigma, rho, beta, dt);
    vec![x1, y1, z1].into_boxed_slice()
}

/// Rössler step. Returns `[x, y, z]`.
#[wasm_bindgen]
#[must_use]
pub fn rossler_step(x: f32, y: f32, z: f32, a: f32, b: f32, c: f32, dt: f32) -> Box<[f32]> {
    let (x1, y1, z1) = prime_dynamics::rossler_step((x, y, z), a, b, c, dt);
    vec![x1, y1, z1].into_boxed_slice()
}

/// Duffing step. Returns `[x, v]`.
#[wasm_bindgen]
#[must_use]
pub fn duffing_step(
    x: f32,
    v: f32,
    t: f32,
    delta: f32,
    alpha: f32,
    beta: f32,
    gamma: f32,
    omega: f32,
    dt: f32,
) -> Box<[f32]> {
    let (x1, v1) = prime_dynamics::duffing_step(
        (x, v),
        t,
        prime_dynamics::DuffingParams {
            delta,
            alpha,
            beta,
            gamma,
            omega,
        },
        dt,
    );
    vec![x1, v1].into_boxed_slice()
}

/// Euler step for a linear ODE `dy/dt = k*y`. Returns new scalar state.
#[wasm_bindgen]
#[must_use]
pub fn euler_step_linear(state: f32, t: f32, dt: f32, k: f32) -> f32 {
    prime_dynamics::euler_step(state, t, dt, |_t, s| k * s)
}

/// Logistic map: `x_next = r * x * (1 - x)`.
#[wasm_bindgen]
#[must_use]
pub fn logistic(x: f32, r: f32) -> f32 {
    prime_dynamics::logistic(x, r)
}

/// Lotka-Volterra predator-prey step. Returns `[x, y]`.
#[wasm_bindgen]
#[must_use]
pub fn lotka_volterra_step(
    x: f32,
    y: f32,
    alpha: f32,
    beta: f32,
    delta: f32,
    gamma: f32,
    dt: f32,
) -> Box<[f32]> {
    let (x1, y1) = prime_dynamics::lotka_volterra_step(x, y, alpha, beta, delta, gamma, dt);
    vec![x1, y1].into_boxed_slice()
}

/// SIR epidemic model step. Returns `[s, i, r]`.
#[wasm_bindgen]
#[must_use]
pub fn sir_step(s: f32, i: f32, r: f32, beta: f32, gamma: f32, dt: f32) -> Box<[f32]> {
    let (s1, i1, r1) = prime_dynamics::sir_step(s, i, r, beta, gamma, dt);
    vec![s1, i1, r1].into_boxed_slice()
}

/// Gray-Scott reaction-diffusion step. Returns `[u, v]`.
#[wasm_bindgen]
#[must_use]
pub fn gray_scott_step(
    u: f32,
    v: f32,
    laplacian_u: f32,
    laplacian_v: f32,
    f: f32,
    k: f32,
    dt: f32,
) -> Box<[f32]> {
    let (u1, v1) = prime_dynamics::gray_scott_step(u, v, laplacian_u, laplacian_v, f, k, dt);
    vec![u1, v1].into_boxed_slice()
}

// ---------------------------------------------------------------------------
// prime-diffusion
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// prime-spatial
// ---------------------------------------------------------------------------

/// Frustum cull an AABB against 6 planes. Each plane is `[nx, ny, nz, d]`.
/// `planes_flat` is `[nx0, ny0, nz0, d0, nx1, ny1, nz1, d1, ..., nx5, ny5, nz5, d5]` (24 floats).
/// Returns `1.0` if visible, `0.0` if culled.
#[expect(clippy::indexing_slicing, reason = "the caller passes 24 numbers")]
#[wasm_bindgen]
#[must_use]
pub fn frustum_cull_aabb(
    min_x: f32,
    min_y: f32,
    min_z: f32,
    max_x: f32,
    max_y: f32,
    max_z: f32,
    planes_flat: &[f32],
) -> f32 {
    let planes: [(f32, f32, f32, f32); 6] = [
        (
            planes_flat[0],
            planes_flat[1],
            planes_flat[2],
            planes_flat[3],
        ),
        (
            planes_flat[4],
            planes_flat[5],
            planes_flat[6],
            planes_flat[7],
        ),
        (
            planes_flat[8],
            planes_flat[9],
            planes_flat[10],
            planes_flat[11],
        ),
        (
            planes_flat[12],
            planes_flat[13],
            planes_flat[14],
            planes_flat[15],
        ),
        (
            planes_flat[16],
            planes_flat[17],
            planes_flat[18],
            planes_flat[19],
        ),
        (
            planes_flat[20],
            planes_flat[21],
            planes_flat[22],
            planes_flat[23],
        ),
    ];
    if prime_spatial::frustum_cull_aabb((min_x, min_y, min_z), (max_x, max_y, max_z), &planes) {
        1.0
    } else {
        0.0
    }
}

// ---------------------------------------------------------------------------
// prime-voronoi
// ---------------------------------------------------------------------------

/// Find nearest Voronoi seed. `seeds_flat` is `[x0, y0, x1, y1, ...]`.
/// Returns `[index, distance]` or `[-1, 0]` if empty.
#[wasm_bindgen]
#[must_use]
pub fn voronoi_nearest_2d(qx: f32, qy: f32, seeds_flat: &[f32]) -> Box<[f32]> {
    let seeds: Vec<(f32, f32)> = seeds_flat
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| (c[0], c[1]))
        .collect();
    match prime_voronoi::voronoi_nearest_2d((qx, qy), &seeds) {
        Some((idx, dist)) => vec![idx as f32, dist].into_boxed_slice(),
        None => vec![-1.0, 0.0].into_boxed_slice(),
    }
}

/// F1 and F2 distances. `seeds_flat` is `[x0, y0, x1, y1, ...]`.
/// Returns `[f1, f2]` or `[-1, -1]` if empty.
#[wasm_bindgen]
#[must_use]
pub fn voronoi_f1_f2_2d(qx: f32, qy: f32, seeds_flat: &[f32]) -> Box<[f32]> {
    let seeds: Vec<(f32, f32)> = seeds_flat
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| (c[0], c[1]))
        .collect();
    match prime_voronoi::voronoi_f1_f2_2d((qx, qy), &seeds) {
        Some((f1, f2)) => vec![f1, f2].into_boxed_slice(),
        None => vec![-1.0, -1.0].into_boxed_slice(),
    }
}

/// Lloyd relaxation step. Both `seeds_flat` and `samples_flat` are `[x0, y0, x1, y1, ...]`.
/// Returns new seeds as flat `[x0, y0, x1, y1, ...]`.
#[wasm_bindgen]
#[must_use]
pub fn lloyd_relax_step_2d(seeds_flat: &[f32], samples_flat: &[f32]) -> Box<[f32]> {
    let seeds: Vec<(f32, f32)> = seeds_flat
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| (c[0], c[1]))
        .collect();
    let samples: Vec<(f32, f32)> = samples_flat
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| (c[0], c[1]))
        .collect();
    let relaxed = prime_voronoi::lloyd_relax_step_2d(&seeds, &samples);
    relaxed
        .into_iter()
        .flat_map(|(x, y)| [x, y])
        .collect::<Vec<f32>>()
        .into_boxed_slice()
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
