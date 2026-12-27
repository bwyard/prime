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
//! | `f64`                  | `number`                             |
//! | `(f32, f32)`           | `Float32Array` of length 2           |
//! | `(f32, f32, f32)`      | `Float32Array` of length 3           |
//! | `(f32, f32, f32, f32)` | `Float32Array` of length 4           |
//! | `(f64, f64)`           | `Float64Array` of length 2           |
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

mod color;
mod convert;
mod diffusion;
mod dynamics;
mod interp;
mod noise;
mod osc;
mod random;
mod sdf;
mod signal;
mod spatial;
mod splines;
mod tempo;
mod voronoi;

pub use color::{
    contrast_ratio, hsl_to_srgb, hsv_to_srgb, linear_to_srgb, luminance, oklab_mix, oklab_to_srgb,
    palette_analogous, palette_complementary, palette_triadic, srgb_to_hsl, srgb_to_hsv,
    srgb_to_linear, srgb_to_oklab,
};
pub use diffusion::{gbm_step, ou_step};
pub use dynamics::{
    duffing_step, euler_step_linear, gray_scott_step, logistic, lorenz_step, lotka_volterra_step,
    rossler_step, sir_step,
};
pub use interp::{
    clamp, ease_in_back, ease_in_bounce, ease_in_circ, ease_in_cubic, ease_in_elastic,
    ease_in_expo, ease_in_out_bounce, ease_in_out_circ, ease_in_out_cubic, ease_in_out_elastic,
    ease_in_out_expo, ease_in_out_quad, ease_in_out_quart, ease_in_out_quint, ease_in_out_sine,
    ease_in_quad, ease_in_quart, ease_in_quint, ease_in_sine, ease_out_back, ease_out_bounce,
    ease_out_circ, ease_out_cubic, ease_out_elastic, ease_out_expo, ease_out_quad, ease_out_quart,
    ease_out_quint, ease_out_sine, inv_lerp, lerp, lerp_clamped, pingpong, remap, repeat,
    smootherstep, smootherstep_range, smoothstep, smoothstep_range,
};
pub use noise::{
    curl_2d, curl_3d, domain_warp_2d, domain_warp_3d, fbm_2d, fbm_3d, perlin_2d, perlin_3d,
    simplex_2d, simplex_3d, value_noise_2d, value_noise_3d, worley_2d,
};
pub use osc::{
    adsr_curve_step, adsr_restart, adsr_step, exp_curve, freq_to_note, glide, jump_rounding,
    lfo_cosine, lfo_sawtooth, lfo_sine, lfo_square, lfo_triangle, note_to_freq, pulse_step,
    saw_step, sync_pulse_step, sync_saw_step, triangle_step,
};
pub use random::{
    halton_2d, halton_3d, poisson_disk_2d, prng_annulus_uniform, prng_bool, prng_disk_uniform,
    prng_exponential, prng_gaussian, prng_gaussian_pair, prng_next, prng_next_with_entropy,
    prng_range_f32, prng_range_usize, van_der_corput,
};
pub use sdf::{
    sdf_box, sdf_capsule, sdf_intersection, sdf_plane, sdf_smooth_intersection,
    sdf_smooth_subtract, sdf_smooth_union, sdf_sphere, sdf_subtract, sdf_torus, sdf_union,
};
pub use signal::{
    deadzone, delay_read, fold_step, ladder_step, ladder_tuned_step, ladder_tuning, low_pass,
    low_pass_coefficient, low_pass_step, smoothdamp, smoothdamp_vec2, smoothdamp_vec3, soft_limit,
    spring, spring_vec2, spring_vec3, svf_step,
};
pub use spatial::frustum_cull_aabb;
pub use splines::{
    b_spline_cubic, bezier_cubic, bezier_cubic_arc_length, bezier_quadratic, catmull_rom, hermite,
    slerp,
};
pub use tempo::{
    bar_and_beat, beats_at, beats_to_nearest_tick, beats_to_samples, beats_to_seconds,
    beats_to_ticks, euclidean_hit, loop_position, ratchet, ratchet_position, rotate_step,
    samples_per_beat, samples_to_beats, seconds_to_beats, swing, ticks_to_beats, unswing,
};
pub use voronoi::{lloyd_relax_step_2d, voronoi_f1_f2_2d, voronoi_nearest_2d};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
