//! What `prime-osc` has, for JavaScript.

use wasm_bindgen::prelude::*;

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
