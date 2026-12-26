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
