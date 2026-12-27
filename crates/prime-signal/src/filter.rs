//! Filters, one sample at a time.

/// Exponential low-pass filter — smooths noisy or rapidly changing input.
///
/// # Math
///
/// One-pole IIR low-pass filter:
///   alpha = 1 − e^(−dt / time_constant)
///   output = previous + alpha × (input − previous)
///         = lerp(previous, input, alpha)
///
/// alpha → 0: heavy smoothing (slow response)
/// alpha → 1: no smoothing (instant response)
///
/// time_constant is the RC constant: time for output to reach ~63% of
/// a step input. Higher time_constant → more smoothing.
///
/// # Arguments
/// * `previous` - Last filtered output (store between calls)
/// * `input` - New raw input sample
/// * `time_constant` - Smoothing time constant (seconds). Must be > 0.
/// * `dt` - Delta time (seconds)
///
/// # Returns
/// New filtered value. Store this as `previous` for the next call.
///
/// # Edge cases
/// * `time_constant <= 0` → clamps to 1e-6
/// * `dt == 0` → returns `previous` unchanged
///
/// # Example
/// ```rust
/// use prime_signal::low_pass;
/// let mut filtered = 0.0f32;
/// for _ in 0..200 {
///     filtered = low_pass(filtered, 1.0, 0.1, 0.016);
/// }
/// assert!((filtered - 1.0).abs() < 0.01);
/// ```
#[must_use]
pub fn low_pass(previous: f32, input: f32, time_constant: f32, dt: f32) -> f32 {
    if dt <= 0.0 {
        return previous;
    }
    low_pass_step(previous, input, low_pass_coefficient(time_constant, dt))
}

/// How far [`low_pass_step`] goes towards its input in one step, for a time constant that stays the same.
///
/// # Math
///   coefficient = 1 − e^(−dt / time_constant)
///
/// For a cutoff in Hz, `time_constant` is 1 / (2π × cutoff).
///
/// # Edge cases
/// * `time_constant <= 0` → treated as 1e-6
/// * `dt <= 0` → 0, which stands still
///
/// # Example
/// ```rust
/// use prime_signal::{low_pass, low_pass_coefficient, low_pass_step};
/// let coefficient = low_pass_coefficient(0.1, 0.016);
/// assert_eq!(low_pass_step(0.2, 1.0, coefficient), low_pass(0.2, 1.0, 0.1, 0.016));
/// ```
#[must_use]
pub fn low_pass_coefficient(time_constant: f32, dt: f32) -> f32 {
    if dt <= 0.0 {
        return 0.0;
    }
    1.0 - (-dt / time_constant.max(1e-6)).exp()
}

/// [`low_pass`] with a coefficient that [`low_pass_coefficient`] has worked out before.
///
/// # Math
///   output = previous + coefficient × (input − previous)
///
/// # Returns
/// New filtered value. Store this as `previous` for the next call.
///
/// # Example
/// ```rust
/// assert_eq!(prime_signal::low_pass_step(1.0, 3.0, 0.25), 1.5);
/// ```
#[must_use]
pub fn low_pass_step(previous: f32, input: f32, coefficient: f32) -> f32 {
    previous + coefficient * (input - previous)
}

/// How many samples later a steady tone comes out of [`low_pass_step`], to keep a loop with that filter in it in tune.
///
/// This is the phase delay: how far the wave itself moves, not how far its loudness does. High tones are delayed less
/// than low ones. For a string that sounds at `freq`, read its [`delay_read`](crate::delay_read) at
/// `sample_rate / freq − 1 − low_pass_delay(coefficient, freq, sample_rate)`.
///
/// # Math
///   w = 2π × freq / sample_rate,  a = 1 − coefficient
///   The filter is H(z) = coefficient / (1 − a / z), and its angle at z = e^(iw) is −delay × w:
///   delay = atan2(a × sin(w), 1 − a × cos(w)) / w
///   For low tones that is a / coefficient.
///
/// 1 − a × cos(w) is worked out as coefficient + 2a × sin²(w / 2), which stays exact when both are small.
///
/// # Arguments
/// * `coefficient` - That of [`low_pass_step`], as from [`low_pass_coefficient`]
/// * `freq` - The tone (Hz)
/// * `sample_rate` - Samples per second
///
/// # Edge cases
/// * `coefficient` is clamped to [1e-9, 1]. At 0 the filter never moves, and the delay is that of one which hardly does: a
///   quarter of a turn less half a sample. With `freq` 0 as well that has no end, and the result is 1e9
/// * Above 1 the filter goes past its input, and a tone comes out up to half a sample early. The result stays 0 there
/// * `freq <= 0` → a / coefficient, which is where the delay goes for low tones
/// * `freq` is at most half of `sample_rate`, where the delay is 0 within rounding
/// * A sample rate below 1 is treated as 1
///
/// # Example
/// ```rust
/// use prime_signal::low_pass_delay;
/// assert!((low_pass_delay(0.25, 0.0, 48_000.0) - 3.0).abs() < 1e-5);
/// // At a quarter of the sample rate, a turn is four samples long.
/// let delay = low_pass_delay(0.25, 12_000.0, 48_000.0);
/// assert!((delay - 0.75_f32.atan() / std::f32::consts::FRAC_PI_2).abs() < 1e-6);
/// ```
#[must_use]
#[expect(
    clippy::manual_clamp,
    reason = "`clamp` would let through what is not a number"
)]
pub fn low_pass_delay(coefficient: f32, freq: f32, sample_rate: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let coefficient = coefficient.max(1e-9).min(1.0);
    let kept = 1.0 - coefficient;
    // Low enough that the delay no longer changes, and still not 0.
    let turn = (TAU * (freq / sample_rate.max(1.0))).max(1e-13).min(PI);
    let across = kept * turn.sin();
    let along = coefficient + 2.0 * kept * (0.5 * turn).sin().powi(2);
    across.atan2(along) / turn
}

/// Exponential high-pass filter — isolates fast changes, removes DC offset.
///
/// # Math
///
/// Derived from low-pass complement:
///   lp = low_pass(previous_lp, input, time_constant, dt)
///   output = input − lp
///
/// Passes high-frequency changes, blocks slow drift.
/// Use for: detecting sudden inputs, removing gravity from accelerometer,
/// isolating transients from a signal.
///
/// # Arguments
/// * `previous_lp` - Last low-pass state (from previous frame)
/// * `input` - New raw input sample
/// * `time_constant` - Cutoff time constant (seconds)
/// * `dt` - Delta time (seconds)
///
/// # Returns
/// `(output, new_lp_state)` — store `new_lp_state` for the next frame.
///
/// # Example
/// ```rust
/// use prime_signal::high_pass;
/// let mut lp_state = 0.0f32;
/// // DC signal — high pass should output ~0 after settling
/// let mut out = 0.0f32;
/// for _ in 0..200 {
///     (out, lp_state) = high_pass(lp_state, 1.0, 0.05, 0.016);
/// }
/// assert!(out.abs() < 0.01);
/// ```
#[must_use]
pub fn high_pass(previous_lp: f32, input: f32, time_constant: f32, dt: f32) -> (f32, f32) {
    let new_lp = low_pass(previous_lp, input, time_constant, dt);
    (input - new_lp, new_lp)
}

/// State of [`svf_step`]. Thread it forward from sample to sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvfState {
    /// Charge of the band-pass integrator.
    pub band: f32,
    /// Charge of the low-pass integrator.
    pub low: f32,
}

impl SvfState {
    /// A filter that has heard nothing yet.
    pub const REST: Self = Self {
        band: 0.0,
        low: 0.0,
    };
}

/// The three outputs of [`svf_step`], all from the same input sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvfOutput {
    /// What is below the cutoff.
    pub low: f32,
    /// What is around the cutoff.
    pub band: f32,
    /// What is above the cutoff.
    pub high: f32,
}

/// Resonant state-variable filter: low-pass, band-pass and high-pass, 12 dB per octave.
///
/// Uses trapezoidal integration, so it stays stable and in tune while the cutoff moves every sample.
///
/// # Math
///   g = tan(π × cutoff / sample_rate),  k = 1 / q
///   v3 = input − s_low
///   band = (s_band + g × v3) / (1 + g × (g + k))
///   low  = s_low + g × band
///   high = input − k × band − low
///   s_band' = 2 × band − s_band,  s_low' = 2 × low − s_low
///
/// # Arguments
/// * `q` - Resonance. `1/√2` is flat, higher values lift the cutoff by a factor of `q`.
///
/// # Returns
/// `(output, new_state)` — thread `new_state` into the next call.
///
/// # Edge cases
/// * `cutoff` is clamped to [1 Hz, 0.49 × sample_rate]
/// * `q` is clamped to at least 0.01
///
/// # Example
/// ```rust
/// use prime_signal::{svf_step, SvfState};
/// let settled = (0..4_800).fold(SvfState::REST, |s, _| svf_step(s, 1.0, 200.0, 0.7, 48_000.0).1);
/// let (out, _) = svf_step(settled, 1.0, 200.0, 0.7, 48_000.0);
/// assert!((out.low - 1.0).abs() < 1e-3 && out.high.abs() < 1e-3);
/// ```
#[must_use]
pub fn svf_step(
    state: SvfState,
    input: f32,
    cutoff: f32,
    q: f32,
    sample_rate: f32,
) -> (SvfOutput, SvfState) {
    let ratio = (cutoff / sample_rate.max(1.0))
        .min(0.49)
        .max(1.0 / sample_rate.max(1.0));
    let g = (std::f32::consts::PI * ratio).tan();
    let k = 1.0 / q.max(0.01);
    let band = (state.band + g * (input - state.low)) / (1.0 + g * (g + k));
    let low = state.low + g * band;
    let output = SvfOutput {
        low,
        band,
        high: input - k * band - low,
    };
    (
        output,
        SvfState {
            band: 2.0 * band - state.band,
            low: 2.0 * low - state.low,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn low_pass_converges_to_input() {
        let mut filtered = 0.0f32;
        for _ in 0..300 {
            filtered = low_pass(filtered, 1.0, 0.1, 0.016);
        }
        assert!((filtered - 1.0).abs() < 0.01, "filtered={filtered}");
    }

    #[test]
    fn low_pass_dt_zero_returns_previous() {
        let result = low_pass(0.5, 1.0, 0.1, 0.0);
        assert!((result - 0.5).abs() < EPSILON);
    }

    #[test]
    fn low_pass_large_time_constant_is_slow() {
        let filtered = low_pass(0.0, 1.0, 10.0, 0.016);
        assert!(
            filtered < 0.01,
            "large TC should respond slowly: {filtered}"
        );
    }

    #[test]
    fn low_pass_small_time_constant_is_fast() {
        let filtered = low_pass(0.0, 1.0, 0.001, 0.016);
        assert!(filtered > 0.9, "small TC should respond fast: {filtered}");
    }

    #[test]
    fn high_pass_dc_signal_approaches_zero() {
        let (mut out, mut lp) = (0.0f32, 0.0f32);
        for _ in 0..300 {
            (out, lp) = high_pass(lp, 1.0, 0.05, 0.016);
        }
        assert!(out.abs() < 0.01, "HP of DC signal should → 0, got {out}");
    }

    #[test]
    fn high_pass_step_produces_initial_output() {
        let (out, _) = high_pass(0.0, 1.0, 0.1, 0.016);
        assert!(out > 0.0, "HP of step should produce positive output");
    }
}
