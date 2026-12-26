//! What `prime-osc` has, for JavaScript.

use prime_osc::{AdsrParams, AdsrStage, AdsrState};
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
    let state = envelope_state(stage, state_value, elapsed);
    let params = AdsrParams {
        attack,
        decay,
        sustain,
        release,
    };
    envelope_numbers(prime_osc::adsr_step(state, &params, gate, dt))
}

/// `adsr_step` with a decay and release that fall fast at first and then level out. `bend` 0 gives `adsr_step`.
///
/// The state is packed as for `adsr_step`. Returns `[level, new_stage, new_value, new_elapsed]`.
///
/// ```
/// let first = prime_wasm::adsr_curve_step(0, 0.0, 0.0, 0.1, 0.1, 0.7, 0.2, 5.0, true, 0.05);
/// assert_eq!(*first, [0.5, 1.0, 0.5, 0.05]);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn adsr_curve_step(
    stage: u32,
    state_value: f32,
    elapsed: f32,
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    bend: f32,
    gate: bool,
    dt: f32,
) -> Box<[f32]> {
    let state = envelope_state(stage, state_value, elapsed);
    let params = AdsrParams {
        attack,
        decay,
        sustain,
        release,
    };
    envelope_numbers(prime_osc::adsr_curve_step(state, &params, bend, gate, dt))
}

/// Starts a note again from the level its envelope has now, so that it does not click.
///
/// The state is packed as for `adsr_step`. Returns `[new_stage, new_value, new_elapsed]` for the next step.
///
/// ```
/// assert_eq!(*prime_wasm::adsr_restart(3, 0.5, 2.0, 0.5, 0.1, 0.5, 0.2, 0.0), [1.0, 0.5, 0.25]);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn adsr_restart(
    stage: u32,
    state_value: f32,
    elapsed: f32,
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    bend: f32,
) -> Box<[f32]> {
    let params = AdsrParams {
        attack,
        decay,
        sustain,
        release,
    };
    let state = envelope_state(stage, state_value, elapsed);
    let restarted = prime_osc::adsr_restart(state, &params, bend);
    // The stage is always the attack.
    vec![1.0, restarted.value, restarted.elapsed].into_boxed_slice()
}

fn envelope_state(stage: u32, value: f32, elapsed: f32) -> AdsrState {
    let stage = match stage {
        1 => AdsrStage::Attack,
        2 => AdsrStage::Decay,
        3 => AdsrStage::Sustain,
        4 => AdsrStage::Release,
        _ => AdsrStage::Done,
    };
    AdsrState {
        stage,
        value,
        elapsed,
    }
}

fn envelope_numbers((level, state): (f32, AdsrState)) -> Box<[f32]> {
    let stage = match state.stage {
        AdsrStage::Attack => 1.0,
        AdsrStage::Decay => 2.0,
        AdsrStage::Sustain => 3.0,
        AdsrStage::Release => 4.0,
        AdsrStage::Done => 0.0,
    };
    vec![level, stage, state.value, state.elapsed].into_boxed_slice()
}

/// Band-limited sawtooth for audio rates. Returns `[sample, new_phase]`.
///
/// ```
/// let wave = prime_wasm::saw_step(0.25, 480.0, 48_000.0);
/// assert!((wave[0] + 0.48).abs() < 1e-5 && (wave[1] - 0.26).abs() < 1e-6);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn saw_step(phase: f32, freq: f32, sample_rate: f32) -> Box<[f32]> {
    let (sample, next) = prime_osc::saw_step(phase, freq, sample_rate);
    vec![sample, next].into_boxed_slice()
}

/// Band-limited pulse wave for audio rates. `width` 0.5 is a square wave. Returns `[sample, new_phase]`.
///
/// ```
/// assert_eq!(prime_wasm::pulse_step(0.25, 480.0, 48_000.0, 0.5)[0], 1.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn pulse_step(phase: f32, freq: f32, sample_rate: f32, width: f32) -> Box<[f32]> {
    let (sample, next) = prime_osc::pulse_step(phase, freq, sample_rate, width);
    vec![sample, next].into_boxed_slice()
}

/// Band-limited triangle for audio rates. Returns `[sample, new_phase]`.
///
/// ```
/// assert!((prime_wasm::triangle_step(0.115, 480.0, 48_000.0)[0] - 0.5).abs() < 1e-5);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn triangle_step(phase: f32, freq: f32, sample_rate: f32) -> Box<[f32]> {
    let (sample, next) = prime_osc::triangle_step(phase, freq, sample_rate);
    vec![sample, next].into_boxed_slice()
}

/// How far an exponential approach has come at `t` in [0, 1]. `bend` 0 is a straight line.
///
/// ```
/// assert_eq!(prime_wasm::exp_curve(0.5, 0.0), 0.5);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn exp_curve(t: f32, bend: f32) -> f32 {
    prime_osc::exp_curve(t, bend)
}

/// Pitch on the way from one frequency to another, by equal intervals in equal times. `t` in [0, 1].
///
/// ```
/// assert!((prime_wasm::glide(110.0, 440.0, 0.5) - 220.0).abs() < 1e-3);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn glide(from: f32, to: f32, t: f32) -> f32 {
    prime_osc::glide(from, to, t)
}

/// Band-limited sawtooth with hard sync, `ratio` times as fast as the pitch. Returns `[sample, new_phase]`.
///
/// ```
/// let wave = prime_wasm::sync_saw_step(0.49, 480.0, 2.5, 48_000.0);
/// assert!((wave[0] + 0.4).abs() < 1e-4 && (wave[1] - 0.5).abs() < 1e-6);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn sync_saw_step(phase: f32, freq: f32, ratio: f32, sample_rate: f32) -> Box<[f32]> {
    let (sample, next) = prime_osc::sync_saw_step(phase, freq, ratio, sample_rate);
    vec![sample, next].into_boxed_slice()
}

/// Band-limited pulse wave with hard sync, `ratio` times as fast as the pitch. Returns `[sample, new_phase]`.
///
/// ```
/// assert_eq!(prime_wasm::sync_pulse_step(0.49, 480.0, 2.5, 48_000.0, 0.5)[0], 1.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn sync_pulse_step(
    phase: f32,
    freq: f32,
    ratio: f32,
    sample_rate: f32,
    width: f32,
) -> Box<[f32]> {
    let (sample, next) = prime_osc::sync_pulse_step(phase, freq, ratio, sample_rate, width);
    vec![sample, next].into_boxed_slice()
}

/// What to add to a wave to round off a jump of any height at `at`. `step` is how far the phase goes in one sample.
///
/// ```
/// assert_eq!(prime_wasm::jump_rounding(0.5, 0.0, 2.0, 0.01), 0.0);
/// assert_eq!(prime_wasm::jump_rounding(0.25, 0.25, 2.0, 0.01), -1.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn jump_rounding(phase: f32, at: f32, height: f32, step: f32) -> f32 {
    prime_osc::jump_rounding(phase, at, height, step)
}

/// Frequency of a note number, where 69 is A4 at 440 Hz.
///
/// ```
/// assert_eq!(prime_wasm::note_to_freq(69.0), 440.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn note_to_freq(note: f32) -> f32 {
    prime_osc::note_to_freq(note)
}

/// Note number of a frequency.
///
/// ```
/// assert_eq!(prime_wasm::freq_to_note(880.0), 81.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn freq_to_note(freq: f32) -> f32 {
    prime_osc::freq_to_note(freq)
}
