//! What holds for every wave.

#![expect(clippy::float_cmp, reason = "the values are exact")]

use prime_osc::*;
use proptest::prelude::*;
use random_numbers::numbers;

const RATE: f32 = 48_000.0;

/// On the corner itself, the four-sample curve is 7/15 of a sample of slope away from the sharp one.
#[test]
fn a_triangle_is_rounded_at_its_corner_by_the_known_amount() {
    let step = 0.1;
    let (corner, next) = triangle_step(0.15, step * RATE, RATE);
    assert!((next - 0.25).abs() < 1e-6);
    let sharp = lfo_triangle(0.25);
    assert!(
        ((sharp - corner).abs() - 4.0 * step * 7.0 / 15.0).abs() < 1e-4,
        "{corner}"
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    /// The band-limited waves are the plain ones, except within two steps of an edge.
    #[test]
    fn away_from_its_edges_a_wave_is_the_plain_one(phase in numbers(0.0_f32..1.0), freq in numbers(20.0_f32..5_000.0), width in numbers(0.25_f32..0.75)) {
        let step = freq / RATE;
        let edge = |at: f32, next: f32| { let d = (next - at).abs(); d.min(1.0 - d) < step * 2.01 };
        let (saw, next) = saw_step(phase, freq, RATE);
        prop_assert!(edge(0.0, next) || (saw - (2.0 * next - 1.0)).abs() < 1e-4, "{saw} at {next}");
        let (pulse, next) = pulse_step(phase, freq, RATE, width);
        prop_assert!(edge(0.0, next) || edge(width, next) || pulse == if next < width { 1.0 } else { -1.0 }, "{pulse} at {next}");
        prop_assert!(saw.abs() <= 1.001 && pulse.abs() <= 1.001);
    }

    #[test]
    fn a_wave_comes_round_after_one_turn(phase in numbers(0.0_f32..1.0)) {
        for wave in [lfo_sine, lfo_triangle, lfo_cosine] {
            prop_assert!((wave(phase) - wave(phase + 1.0)).abs() < 1e-4);
            // The second half is the first one upside down.
            prop_assert!((wave(phase) + wave(phase + 0.5)).abs() < 1e-4);
        }
        prop_assert!((lfo_cosine(phase) - lfo_sine(phase + 0.25)).abs() < 1e-4);
    }
}
