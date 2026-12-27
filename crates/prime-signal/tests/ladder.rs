//! The ladder against the response that four stages in a loop have on paper.

mod ladders;

use ladders::{RATE, loudest, ring};
use prime_signal::{LadderState, ladder_step};
use proptest::prelude::*;
use random_numbers::numbers;

#[test]
fn a_quiet_sound_is_filtered_as_on_paper() {
    ladders::check_quiet_sounds(ladder_step);
}

#[test]
fn it_falls_by_24_and_12_decibels_in_each_octave() {
    ladders::check_slopes(ladder_step);
}

#[test]
fn it_sings_as_loud_as_its_documentation_says() {
    ladders::check_loudness(ladder_step);
}

/// Above a resonance of 1 a click is enough, and it sings at the cutoff for as long as one likes. Below, it dies away.
#[test]
fn from_a_resonance_of_1_it_sings_at_its_cutoff() {
    for cutoff in [110.0, 1_000.0, 5_000.0] {
        let sings = ring(ladder_step, cutoff, 1.1);
        let turns = ladders::pitch(&sings);
        assert!(
            (turns / cutoff - 1.0).abs() < 0.01,
            "{turns} Hz, not {cutoff}"
        );
        assert!(
            (0.05..1.0).contains(&loudest(&sings)),
            "{cutoff}: {}",
            loudest(&sings)
        );
        assert!(loudest(&ring(ladder_step, cutoff, 0.9)) < 1e-4);
    }
}

#[test]
fn a_sample_rate_that_makes_no_sense_gives_numbers_all_the_same() {
    ladders::check_strange_sample_rates(ladder_step);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// With everything turned at every sample.
    #[test]
    fn it_never_runs_away(loud in numbers(0.0_f32..100.0), low in numbers(-10.0_f32..12_000.0), high in numbers(-10.0_f32..12_000.0), resonance in numbers(-1.0_f32..3.0)) {
        let mut state = LadderState::REST;
        for n in 0..2_000_u16 {
            let input = if n % 37 < 18 { loud } else { -loud };
            let cutoff = if n % 3 == 0 { low } else { high };
            let (output, next) = ladder_step(state, input, cutoff, resonance, RATE);
            prop_assert!(output.low_12.abs() <= 1.001 && output.low_24.abs() <= 1.001, "{output:?}");
            state = next;
        }
    }

    #[test]
    fn it_stays_finite_up_to_half_the_sample_rate(loud in numbers(0.0_f32..100.0), cutoff in numbers(12_000.0_f32..100_000.0), resonance in numbers(0.0_f32..3.0)) {
        let mut state = LadderState::REST;
        for n in 0..2_000_u16 {
            let (output, next) = ladder_step(state, if n % 2 == 0 { loud } else { -loud }, cutoff, resonance, RATE);
            prop_assert!(output.low_24.abs() < 20.0, "{output:?}");
            state = next;
        }
    }
}
