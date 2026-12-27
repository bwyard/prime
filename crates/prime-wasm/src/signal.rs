//! What `prime-signal` has, for JavaScript.

use wasm_bindgen::prelude::*;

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

/// Resonant state-variable filter. `band` and `low` are the state after the sample before, 0 and 0 at the start.
/// Returns `[low, band, high, new_state_band, new_state_low]`.
///
/// ```
/// assert_eq!(*prime_wasm::svf_step(0.0, 0.0, 0.0, 200.0, 0.7, 48_000.0), [0.0; 5]);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn svf_step(
    band: f32,
    low: f32,
    input: f32,
    cutoff: f32,
    q: f32,
    sample_rate: f32,
) -> Box<[f32]> {
    let state = prime_signal::SvfState { band, low };
    let (output, next) = prime_signal::svf_step(state, input, cutoff, q, sample_rate);
    vec![output.low, output.band, output.high, next.band, next.low].into_boxed_slice()
}

/// Ladder low-pass. `stages` is the state after the sample before, four zeros at the start. A missing one counts as 0.
/// Returns `[low_12, low_24, ...new_stages]`.
///
/// ```
/// assert_eq!(*prime_wasm::ladder_step(&[0.0; 4], 0.0, 200.0, 0.5, 48_000.0), [0.0; 6]);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn ladder_step(
    stages: &[f32],
    input: f32,
    cutoff: f32,
    resonance: f32,
    sample_rate: f32,
) -> Box<[f32]> {
    let stages = [0, 1, 2, 3].map(|n| stages.get(n).copied().unwrap_or(0.0));
    let state = prime_signal::LadderState { stages };
    let (output, next) = prime_signal::ladder_step(state, input, cutoff, resonance, sample_rate);
    let [s1, s2, s3, s4] = next.stages;
    vec![output.low_12, output.low_24, s1, s2, s3, s4].into_boxed_slice()
}

/// Cutoff and resonance of a ladder, worked out once for `ladder_tuned_step`. Returns `[pass, hold, feedback, share]`.
///
/// ```
/// assert_eq!(prime_wasm::ladder_tuning(200.0, 0.5, 48_000.0)[2], 2.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn ladder_tuning(cutoff: f32, resonance: f32, sample_rate: f32) -> Box<[f32]> {
    let tuning = prime_signal::ladder_tuning(cutoff, resonance, sample_rate);
    vec![tuning.pass, tuning.hold, tuning.feedback, tuning.share].into_boxed_slice()
}

/// `ladder_step` with a tuning from `ladder_tuning`. A number that is missing counts as 0.
/// Returns `[low_12, low_24, ...new_stages]`.
///
/// ```
/// let tuning = prime_wasm::ladder_tuning(200.0, 0.5, 48_000.0);
/// assert_eq!(
///     prime_wasm::ladder_tuned_step(&[0.0; 4], 0.3, &tuning),
///     prime_wasm::ladder_step(&[0.0; 4], 0.3, 200.0, 0.5, 48_000.0)
/// );
/// ```
#[wasm_bindgen]
#[must_use]
pub fn ladder_tuned_step(stages: &[f32], input: f32, tuning: &[f32]) -> Box<[f32]> {
    let four = |numbers: &[f32]| [0, 1, 2, 3].map(|n| numbers.get(n).copied().unwrap_or(0.0));
    let [pass, hold, feedback, share] = four(tuning);
    let tuning = prime_signal::LadderTuning {
        pass,
        hold,
        feedback,
        share,
    };
    let state = prime_signal::LadderState {
        stages: four(stages),
    };
    let (output, next) = prime_signal::ladder_tuned_step(state, input, tuning);
    let [s1, s2, s3, s4] = next.stages;
    vec![output.low_12, output.low_24, s1, s2, s3, s4].into_boxed_slice()
}

/// How far `low_pass_step` goes towards its input in one step.
///
/// ```
/// assert_eq!(prime_wasm::low_pass_coefficient(0.1, 0.0), 0.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn low_pass_coefficient(time_constant: f32, dt: f32) -> f32 {
    prime_signal::low_pass_coefficient(time_constant, dt)
}

/// `low_pass` with a coefficient from `low_pass_coefficient`.
///
/// ```
/// assert_eq!(prime_wasm::low_pass_step(1.0, 3.0, 0.25), 1.5);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn low_pass_step(previous: f32, input: f32, coefficient: f32) -> f32 {
    prime_signal::low_pass_step(previous, input, coefficient)
}

/// Reads a delay line between two samples. `newest` is the index of the newest sample in `ring`.
///
/// ```
/// assert_eq!(prime_wasm::delay_read(&[5.0, 0.0, 1.0, 2.0, 3.0, 4.0], 0, 2.0), 3.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn delay_read(ring: &[f32], newest: usize, delay: f32) -> f32 {
    prime_signal::delay_read(ring, newest, delay)
}

/// Wave folder. `previous` is the input of the call before.
///
/// ```
/// assert_eq!(prime_wasm::fold_step(0.0, 0.0), 0.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn fold_step(previous: f32, input: f32) -> f32 {
    prime_signal::fold_step(previous, input)
}

/// Soft limiter that leaves everything up to `knee` as it is.
///
/// ```
/// assert_eq!(prime_wasm::soft_limit(0.5, 0.8), 0.5);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn soft_limit(x: f32, knee: f32) -> f32 {
    prime_signal::soft_limit(x, knee)
}
