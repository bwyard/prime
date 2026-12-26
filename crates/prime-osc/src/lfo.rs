//! Plain waves, and a step along any of them.

use crate::band_limited::turn;
use std::f32::consts::TAU;

/// Sine wave at normalised phase.
///
/// # Math
///   y = sin(phase × 2π)
///
/// # Arguments
/// * `phase` - Normalised phase in [0, 1). Wraps automatically.
///
/// # Returns
/// Value in [-1, 1].
///
/// # Example
/// ```rust
/// let y = prime_osc::lfo_sine(0.25); // ≈ 1.0 — quarter cycle
/// assert!((y - 1.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn lfo_sine(phase: f32) -> f32 {
    (phase * TAU).sin()
}

/// Triangle wave at normalised phase. Phase-aligned with lfo_sine (peak at 0.25).
///
/// # Math
///   p = frac(phase + 0.75)
///   y = 2 × |2p − 1| − 1
///
/// # Arguments
/// * `phase` - Normalised phase in [0, 1). Wraps automatically.
///
/// # Returns
/// Value in [-1, 1]. Zero at phase=0, peaks at phase=0.25, troughs at phase=0.75.
///
/// # Example
/// ```rust
/// let y = prime_osc::lfo_triangle(0.25); // 1.0 — peak
/// assert!((y - 1.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn lfo_triangle(phase: f32) -> f32 {
    let p = (phase + 0.75) - (phase + 0.75).floor();
    2.0 * (2.0 * p - 1.0).abs() - 1.0
}

/// Sawtooth wave at normalised phase (rising).
///
/// # Math
///   y = 2 × frac(phase) − 1
///
/// # Arguments
/// * `phase` - Normalised phase in [0, 1). Wraps automatically.
///
/// # Returns
/// Value in [-1, 1). Rises from -1 to +1, resets at each cycle.
///
/// # Example
/// ```rust
/// let y = prime_osc::lfo_sawtooth(0.0); // -1.0 — start of cycle
/// assert!((y + 1.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn lfo_sawtooth(phase: f32) -> f32 {
    let p = phase - phase.floor();
    2.0 * p - 1.0
}

/// Cosine LFO. `phase` in [0, 1] maps to one full cycle.
///
/// # Math
///   y = cos(phase × 2π)
///
/// # Example
/// ```rust
/// # use prime_osc::lfo_cosine;
/// assert!((lfo_cosine(0.0) - 1.0).abs() < 1e-5);
/// assert!((lfo_cosine(0.5) - (-1.0)).abs() < 1e-5);
/// ```
#[must_use]
pub fn lfo_cosine(phase: f32) -> f32 {
    (phase * TAU).cos()
}

/// Square wave at normalised phase.
///
/// # Math
///   y = +1 if frac(phase) < width, else -1
///
/// # Arguments
/// * `phase` - Normalised phase in [0, 1).
/// * `width` - Duty cycle in (0, 1). 0.5 = 50% square. Clamped to (0.001, 0.999).
///
/// # Returns
/// Value in {-1, +1}.
///
/// # Edge cases
/// * `width=0.5` → symmetric square wave
///
/// # Example
/// ```rust
/// let y = prime_osc::lfo_square(0.1, 0.5); // 1.0 — first half of cycle
/// assert!((y - 1.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn lfo_square(phase: f32, width: f32) -> f32 {
    let p = phase - phase.floor();
    let w = width.clamp(0.001, 0.999);
    if p < w { 1.0 } else { -1.0 }
}

/// Advance oscillator phase by one sample and return (sample, new_phase).
///
/// # Math
///   new_phase = frac(phase + freq / sample_rate)
///   y = shape(new_phase)
///
/// # Arguments
/// * `phase` - Current phase in [0, 1).
/// * `freq` - Frequency in Hz.
/// * `sample_rate` - Sample rate in Hz (e.g. 44100.0).
/// * `shape` - Shape function — lfo_sine, lfo_triangle, etc.
///
/// # Returns
/// `(sample, new_phase)` — thread `new_phase` into the next call.
///
/// # Example
/// ```rust
/// let (y, next) = prime_osc::osc_step(0.0, 440.0, 44100.0, prime_osc::lfo_sine);
/// ```
#[must_use]
pub fn osc_step(phase: f32, freq: f32, sample_rate: f32, shape: fn(f32) -> f32) -> (f32, f32) {
    let sr = sample_rate.max(1.0);
    let new_phase = turn(phase + freq / sr);
    (shape(new_phase), new_phase)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPS;

    // lfo_sine
    #[test]
    fn sine_zero_phase() {
        assert!((lfo_sine(0.0)).abs() < EPS);
    }

    #[test]
    fn sine_quarter_phase() {
        assert!((lfo_sine(0.25) - 1.0).abs() < EPS);
    }

    #[test]
    fn sine_half_phase() {
        assert!((lfo_sine(0.5)).abs() < EPS);
    }

    #[test]
    fn sine_three_quarter_phase() {
        assert!((lfo_sine(0.75) + 1.0).abs() < EPS);
    }

    #[test]
    fn sine_range() {
        (0..1000)
            .map(|i| lfo_sine(i as f32 / 1000.0))
            .for_each(|v| {
                assert!((-1.0 - EPS..=1.0 + EPS).contains(&v));
            });
    }

    // lfo_triangle
    #[test]
    fn triangle_zero() {
        assert!((lfo_triangle(0.0)).abs() < EPS);
    }

    #[test]
    fn triangle_quarter() {
        assert!((lfo_triangle(0.25) - 1.0).abs() < EPS);
    }

    #[test]
    fn triangle_half() {
        assert!((lfo_triangle(0.5)).abs() < EPS);
    }

    #[test]
    fn triangle_three_quarter() {
        assert!((lfo_triangle(0.75) + 1.0).abs() < EPS);
    }

    #[test]
    fn triangle_range() {
        (0..1000)
            .map(|i| lfo_triangle(i as f32 / 1000.0))
            .for_each(|v| {
                assert!((-1.0 - EPS..=1.0 + EPS).contains(&v));
            });
    }

    // lfo_sawtooth
    #[test]
    fn sawtooth_zero() {
        assert!((lfo_sawtooth(0.0) + 1.0).abs() < EPS);
    }

    #[test]
    fn sawtooth_half() {
        assert!((lfo_sawtooth(0.5)).abs() < EPS);
    }

    #[test]
    fn sawtooth_range() {
        (0..1000)
            .map(|i| lfo_sawtooth(i as f32 / 1000.0))
            .for_each(|v| {
                assert!((-1.0 - EPS..=1.0 + EPS).contains(&v));
            });
    }

    // lfo_cosine
    #[test]
    fn cosine_zero_phase() {
        assert!((lfo_cosine(0.0) - 1.0).abs() < EPS);
    }

    #[test]
    fn cosine_quarter_phase() {
        assert!((lfo_cosine(0.25)).abs() < EPS);
    }

    #[test]
    fn cosine_half_phase() {
        assert!((lfo_cosine(0.5) + 1.0).abs() < EPS);
    }

    #[test]
    fn cosine_three_quarter_phase() {
        assert!((lfo_cosine(0.75)).abs() < EPS);
    }

    #[test]
    fn cosine_range() {
        (0..1000)
            .map(|i| lfo_cosine(i as f32 / 1000.0))
            .for_each(|v| {
                assert!((-1.0 - EPS..=1.0 + EPS).contains(&v));
            });
    }

    // lfo_square
    #[test]
    fn square_first_half() {
        assert!((lfo_square(0.1, 0.5) - 1.0).abs() < EPS);
    }

    #[test]
    fn square_second_half() {
        assert!((lfo_square(0.6, 0.5) + 1.0).abs() < EPS);
    }

    #[test]
    fn square_narrow_duty() {
        // 10% duty: phase 0.05 → high, phase 0.15 → low
        assert!((lfo_square(0.05, 0.1) - 1.0).abs() < EPS);
        assert!((lfo_square(0.15, 0.1) + 1.0).abs() < EPS);
    }

    // osc_step
    #[test]
    fn osc_phase_advances() {
        let (_, p1) = osc_step(0.0, 440.0, 44100.0, lfo_sine);
        assert!((p1 - 440.0 / 44100.0).abs() < EPS);
    }

    #[test]
    fn osc_phase_wraps() {
        let (_, p1) = osc_step(0.99, 440.0, 44100.0, lfo_sine);
        assert!(p1 < 1.0);
    }

    #[test]
    fn osc_deterministic() {
        let (y1, _) = osc_step(0.25, 440.0, 44100.0, lfo_sine);
        let (y2, _) = osc_step(0.25, 440.0, 44100.0, lfo_sine);
        assert_eq!(y1, y2);
    }
}
