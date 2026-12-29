//! prime-interp — Interpolation, easing, and smoothstep functions.
//!
//! # Modules
//! - Basic: [`lerp`], [`inv_lerp`], [`remap`], [`step_toward`]
//! - Smooth: [`smoothstep`], [`smootherstep`]
//! - Easing: quad, cubic, quart, quint, sine, expo, circ, elastic, bounce
//!
//! # Naming convention
//! - `ease_in_*` — slow start, fast end
//! - `ease_out_*` — fast start, slow end
//! - `ease_in_out_*` — slow start, slow end, fast middle
//!
//! All easing functions take `t` in [0, 1] and return a value in [0, 1]
//! (elastic and bounce may briefly exceed this range intentionally).

#![forbid(unsafe_code)]

mod ease;
mod linear;
mod smooth;
#[cfg(test)]
mod test_support;

pub use ease::{
    ease_in_back, ease_in_bounce, ease_in_circ, ease_in_cubic, ease_in_elastic, ease_in_expo,
    ease_in_out_bounce, ease_in_out_circ, ease_in_out_cubic, ease_in_out_elastic, ease_in_out_expo,
    ease_in_out_quad, ease_in_out_quart, ease_in_out_quint, ease_in_out_sine, ease_in_quad,
    ease_in_quart, ease_in_quint, ease_in_sine, ease_out_back, ease_out_bounce, ease_out_circ,
    ease_out_cubic, ease_out_elastic, ease_out_expo, ease_out_quad, ease_out_quart, ease_out_quint,
    ease_out_sine,
};
pub use linear::{inv_lerp, lerp, lerp_clamped, pingpong, remap, repeat, step_toward};
pub use smooth::{smootherstep, smoothstep};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
