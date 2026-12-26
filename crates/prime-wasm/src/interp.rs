//! What `prime-interp` has, for JavaScript.

use wasm_bindgen::prelude::*;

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
