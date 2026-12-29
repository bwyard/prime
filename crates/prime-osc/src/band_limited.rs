//! Waves with corners, without the false tones that corners bring.

use crate::{lfo_square, lfo_triangle};

/// Distance from the smoothed jump to the sharp one, `t` samples away from it.
pub(crate) fn blep_residual(t: f32) -> f32 {
    if t >= 2.0 {
        0.0
    } else if t >= 1.0 {
        (2.0 - t).powi(4) / 12.0
    } else {
        1.0 - t * (4.0 / 3.0 - t * t * (2.0 / 3.0 - t / 4.0))
    }
}

/// Correction that rounds off an upward jump of height 2 at phase 0 (four-sample PolyBLEP).
///
/// `step` is the phase advance per sample.
pub(crate) fn poly_blep(phase: f32, step: f32) -> f32 {
    if step <= 0.0 {
        return 0.0;
    }
    blep_residual((1.0 - phase) / step) - blep_residual(phase / step)
}

/// What to add to a wave to round off a jump of any height, anywhere in its turn. For waves of your own.
///
/// # Math
///   distance = frac(phase − at) / step, and (1 − frac(phase − at)) / step to the next one
///   y = height / 2 × (residual(to the next) − residual(since the last))
///
/// It reaches two samples to each side of the jump, and is 0 everywhere else.
///
/// # Arguments
/// * `phase` - Where the wave is, from 0 to 1
/// * `at` - Where the jump is, from 0 to 1
/// * `height` - How far it goes up, less than 0 for down
/// * `step` - How far the phase goes in one sample, freq / sample_rate. With 0 or less nothing is rounded off
///
/// Add one for every jump. Up to a step of a quarter, each stands for itself.
///
/// # Example
/// ```rust
/// // The jump of a saw at the end of its turn, which goes down by 2.
/// let phase = 0.995;
/// let saw = 2.0 * phase - 1.0 + prime_osc::jump_rounding(phase, 0.0, -2.0, 0.01);
/// assert!((saw - prime_osc::saw_step(0.985, 480.0, 48_000.0).0).abs() < 1e-3);
/// ```
#[must_use]
pub fn jump_rounding(phase: f32, at: f32, height: f32, step: f32) -> f32 {
    0.5 * height * poly_blep(turn_forward(phase - at), step)
}

/// `x.fract()`, without its library call for a phase that is at most one turn too far.
pub(crate) fn turn(x: f32) -> f32 {
    if (0.0..1.0).contains(&x) {
        // Like the library, never a negative zero.
        x + 0.0
    } else if (1.0..2.0).contains(&x) {
        x - 1.0
    } else {
        x.fract()
    }
}

/// `x.rem_euclid(1.0)`, without its library call for a phase that is at most one turn off.
fn turn_forward(x: f32) -> f32 {
    if x > -1.0 && x < 0.0 {
        x + 1.0
    } else if (0.0..1.0).contains(&x) {
        x
    } else if (1.0..2.0).contains(&x) {
        x - 1.0
    } else {
        x.rem_euclid(1.0)
    }
}

pub(crate) fn phase_step(freq: f32, sample_rate: f32) -> f32 {
    (freq / sample_rate.max(1.0)).clamp(0.0, 0.5)
}

/// Sawtooth for audio rates: like [`osc_step`](crate::osc_step) with [`lfo_sawtooth`](crate::lfo_sawtooth), with far less aliasing.
///
/// # Math
///   d = freq / sample_rate
///   new_phase = frac(phase + d)
///   y = 2 × new_phase − 1 − blep(new_phase, d)
///
/// where `blep` replaces the jump with a smooth curve, two samples wide on each side.
/// The curve also softens the top end: about 2.5 dB at 10 kHz with a 48 kHz sample rate.
///
/// # Returns
/// `(sample, new_phase)` — thread `new_phase` into the next call.
///
/// # Edge cases
/// * `freq < 0` → treated as 0; `freq` above half the sample rate → treated as half
///
/// # Example
/// ```rust
/// let (y, next) = prime_osc::saw_step(0.25, 480.0, 48_000.0);
/// assert!((next - 0.26).abs() < 1e-6);
/// assert!((y + 0.48).abs() < 1e-5);
/// ```
#[must_use]
pub fn saw_step(phase: f32, freq: f32, sample_rate: f32) -> (f32, f32) {
    let step = phase_step(freq, sample_rate);
    let new_phase = turn(phase + step);
    (
        2.0 * new_phase - 1.0 - poly_blep(new_phase, step),
        new_phase,
    )
}

fn pulse_width(width: f32) -> f32 {
    width.clamp(0.001, 0.999)
}

/// Pulse wave for audio rates: like [`osc_step`](crate::osc_step) with [`lfo_square`](crate::lfo_square), with far less aliasing.
///
/// # Math
///   d = freq / sample_rate
///   new_phase = frac(phase + d)
///   y = square(new_phase, width) + blep(new_phase, d) − blep(frac(new_phase − width), d)
///
/// # Returns
/// `(sample, new_phase)` — thread `new_phase` into the next call.
///
/// # Edge cases
/// * `freq < 0` → treated as 0; `freq` above half the sample rate → treated as half
/// * `width` is clamped to [0.001, 0.999]; 0.5 is a square wave
/// * The mean is 2 × width − 1, so a narrow pulse sits far below 0, and a width that jumps makes a thump.
///   [`centered_pulse_step`] has a mean of 0
///
/// # Example
/// ```rust
/// let (y, _) = prime_osc::pulse_step(0.25, 480.0, 48_000.0, 0.5);
/// assert_eq!(y, 1.0);
/// ```
#[must_use]
pub fn pulse_step(phase: f32, freq: f32, sample_rate: f32, width: f32) -> (f32, f32) {
    let step = phase_step(freq, sample_rate);
    let new_phase = turn(phase + step);
    let since_fall = turn_forward(new_phase - pulse_width(width));
    let sample =
        lfo_square(new_phase, width) + poly_blep(new_phase, step) - poly_blep(since_fall, step);
    (sample, new_phase)
}

/// [`pulse_step`] moved up or down so that its mean is 0, whatever its width. Its width can move without a thump.
///
/// # Math
///   y = pulse(phase, width) − (2 × width − 1)
///
/// # Returns
/// `(sample, new_phase)` — thread `new_phase` into the next call.
///
/// # Edge cases
/// * Those of [`pulse_step`]
/// * It is 2 from top to bottom at every width, so one side of a narrow pulse goes to almost 2
///
/// # Example
/// ```rust
/// // High for a tenth of its turn: at 1.8, and at -0.2 for the rest.
/// let (high, _) = prime_osc::centered_pulse_step(0.04, 480.0, 48_000.0, 0.1);
/// let (low, _) = prime_osc::centered_pulse_step(0.5, 480.0, 48_000.0, 0.1);
/// assert!((high - 1.8).abs() < 1e-6 && (low + 0.2).abs() < 1e-6);
/// ```
#[must_use]
pub fn centered_pulse_step(phase: f32, freq: f32, sample_rate: f32, width: f32) -> (f32, f32) {
    let (sample, new_phase) = pulse_step(phase, freq, sample_rate, width);
    (sample - (2.0 * pulse_width(width) - 1.0), new_phase)
}

/// Distance from the smoothed corner to the sharp one, `t` samples away from it, for a slope change of 2.
///
/// The integral of [`blep_residual`] from `t` to 2.
fn blamp_residual(t: f32) -> f32 {
    if t >= 2.0 {
        0.0
    } else if t >= 1.0 {
        (2.0 - t).powi(5) / 60.0
    } else {
        7.0 / 15.0 - t * (1.0 - t * (2.0 / 3.0 - t * t * (1.0 / 6.0 - t / 20.0)))
    }
}

/// Correction that rounds off a corner at phase 0 whose slope rises by 2 per sample.
fn poly_blamp(phase: f32, step: f32) -> f32 {
    if step <= 0.0 {
        return 0.0;
    }
    blamp_residual((1.0 - phase) / step) + blamp_residual(phase / step)
}

/// Triangle for audio rates: like [`osc_step`](crate::osc_step) with [`lfo_triangle`](crate::lfo_triangle), with far less aliasing.
///
/// # Math
///   d = freq / sample_rate
///   new_phase = frac(phase + d)
///   y = triangle(new_phase) + 4d × (blamp(frac(new_phase − 0.75), d) − blamp(frac(new_phase − 0.25), d))
///
/// where `blamp` replaces each corner with a smooth curve, two samples wide on each side.
///
/// # Returns
/// `(sample, new_phase)` — thread `new_phase` into the next call.
///
/// # Edge cases
/// * `freq < 0` → treated as 0; `freq` above half the sample rate → treated as half
///
/// # Example
/// ```rust
/// let (y, next) = prime_osc::triangle_step(0.115, 480.0, 48_000.0);
/// assert!((next - 0.125).abs() < 1e-6);
/// assert!((y - 0.5).abs() < 1e-5);
/// ```
#[must_use]
pub fn triangle_step(phase: f32, freq: f32, sample_rate: f32) -> (f32, f32) {
    let step = phase_step(freq, sample_rate);
    let new_phase = turn(phase + step);
    let since = |corner: f32| turn_forward(new_phase - corner);
    let rounding = poly_blamp(since(0.75), step) - poly_blamp(since(0.25), step);
    (lfo_triangle(new_phase) + 4.0 * step * rounding, new_phase)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every kind of value a phase can have, and the ones it should never have.
    fn phases() -> impl Iterator<Item = f32> {
        let near_whole = (-3..=3).flat_map(|whole| {
            let whole = whole as f32;
            [whole.next_down(), whole, whole.next_up()]
        });
        (-40_000..40_000)
            .map(|n| n as f32 / 9_999.7)
            .chain(near_whole)
            .chain([
                -0.0,
                1e-30,
                -1e-30,
                1e9,
                -1e9,
                f32::MAX,
                f32::INFINITY,
                f32::NAN,
            ])
    }

    #[test]
    fn a_turn_is_bit_for_bit_what_the_library_gives() {
        for x in phases() {
            assert_eq!(turn(x).to_bits(), x.fract().to_bits(), "{x}");
            assert_eq!(
                turn_forward(x).to_bits(),
                x.rem_euclid(1.0).to_bits(),
                "{x}"
            );
        }
    }
}
