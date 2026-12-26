//! What `prime-splines` has, for JavaScript.

use wasm_bindgen::prelude::*;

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
