//! Waves put together from jumps, next to those that are ready-made.

use prime_osc::{jump_rounding, lfo_square, pulse_step, saw_step};
use proptest::prelude::*;
use random_numbers::numbers;

const RATE: f32 = 48_000.0;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    #[test]
    fn a_saw_and_a_pulse_can_be_built_from_it(phase in numbers(0.0_f32..1.0), freq in numbers(1.0_f32..12_000.0), width in numbers(0.01_f32..0.99)) {
        let step = freq / RATE;
        let (saw, next) = saw_step(phase, freq, RATE);
        prop_assert!((2.0 * next - 1.0 + jump_rounding(next, 0.0, -2.0, step) - saw).abs() < 1e-6);
        let (pulse, next) = pulse_step(phase, freq, RATE, width);
        let mine = lfo_square(next, width) + jump_rounding(next, 0.0, 2.0, step) + jump_rounding(next, width, -2.0, step);
        prop_assert!((mine - pulse).abs() < 1e-6, "{mine}, not {pulse}");
    }

    /// Half as high needs half as much, and it is where the jump is.
    #[test]
    fn it_grows_with_the_height_and_goes_where_the_jump_is(phase in numbers(0.0_f32..1.0), at in numbers(0.0_f32..1.0), height in numbers(-4.0_f32..4.0)) {
        let one = jump_rounding(phase, at, 1.0, 0.01);
        prop_assert!((jump_rounding(phase, at, height, 0.01) - height * one).abs() < 1e-5);
        let away = (phase - at).abs().min(1.0 - (phase - at).abs());
        prop_assert!(one.abs() <= 0.5 + 1e-6);
        prop_assert!(away < 0.02 || one == 0.0, "{one} at {away}");
        prop_assert!(jump_rounding(phase, at, height, 0.0) == 0.0);
    }
}
