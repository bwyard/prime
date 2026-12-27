//! The ladder against the response that four stages in a loop have on paper.

use prime_signal::{LadderOutput, LadderState, ladder_step};
use proptest::prelude::*;
use random_numbers::numbers;
use std::f64::consts::{PI, TAU};

const RATE: f32 = 48_000.0;

/// Outputs for a sine of this level.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the filter takes f32 samples"
)]
fn sine(hz: f64, level: f64, cutoff: f32, resonance: f32, samples: u32) -> Vec<LadderOutput> {
    (0..samples)
        .scan(LadderState::REST, |state, n| {
            let input = level * (TAU * (hz * f64::from(n) / 48_000.0).fract()).sin();
            let (output, next) = ladder_step(*state, input as f32, cutoff, resonance, RATE);
            *state = next;
            Some(output)
        })
        .collect()
}

/// How much louder a quiet sine comes out, once the filter has settled.
fn gain(hz: f64, cutoff: f32, resonance: f32, pick: fn(&LadderOutput) -> f32) -> f64 {
    let level = 1e-3;
    let heard = sine(hz, level, cutoff, resonance, 48_000);
    let settled = 24_000;
    let power: f64 = heard
        .iter()
        .skip(settled)
        .map(|out| f64::from(pick(out)).powi(2))
        .sum();
    (2.0 * power / 24_000.0).sqrt() / level
}

/// The same on paper: four stages of 1 / (1 + iw) in a loop, where w is bent as the integration bends it.
fn on_paper(hz: f64, cutoff: f64, resonance: f64, stages: i32) -> f64 {
    let warped = |hz: f64| (PI * hz / 48_000.0).tan();
    let w = warped(hz) / warped(cutoff);
    let (size, turn) = ((1.0 + w * w).sqrt().recip(), -w.atan());
    let k = 4.0 * resonance;
    let loop_size = k * size.powi(4);
    let round = (1.0 + loop_size * (4.0 * turn).cos()).hypot(loop_size * (4.0 * turn).sin());
    size.powi(stages) / round
}

#[test]
fn a_quiet_sound_is_filtered_as_on_paper() {
    for (cutoff, resonance) in [(1_000.0, 0.0), (1_000.0, 0.5), (300.0, 0.9), (9_000.0, 0.7)] {
        for hz in [50.0, 300.0, 900.0, 1_000.0, 2_000.0, 8_000.0] {
            for (stages, pick) in [
                (2, (|out| out.low_12) as fn(&LadderOutput) -> f32),
                (4, |out| out.low_24),
            ] {
                let (heard, paper) = (
                    gain(hz, cutoff, resonance, pick),
                    on_paper(hz, f64::from(cutoff), f64::from(resonance), stages),
                );
                assert!(
                    (heard - paper).abs() < 0.005 * paper + 2e-5,
                    "{hz} Hz through {cutoff}, {resonance}, {stages} stages: {heard}, not {paper}"
                );
            }
        }
    }
}

#[test]
fn it_falls_by_24_and_12_decibels_in_each_octave() {
    let fall =
        |pick| 20.0 * (gain(2_000.0, 100.0, 0.0, pick) / gain(1_000.0, 100.0, 0.0, pick)).log10();
    let (four, two) = (fall(|out| out.low_24), fall(|out| out.low_12));
    assert!(
        (-26.0..-23.0).contains(&four) && (-13.0..-11.5).contains(&two),
        "{four} {two}"
    );
}

/// What is left of a click after a second, for another one.
fn ring(cutoff: f32, resonance: f32) -> Vec<f32> {
    (0..96_000)
        .scan(LadderState::REST, |state, n| {
            let input = if n == 0 { 1.0 } else { 0.0 };
            let (output, next) = ladder_step(*state, input, cutoff, resonance, RATE);
            *state = next;
            Some(output.low_24)
        })
        .skip(48_000)
        .collect()
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |most, x| most.max(x.abs()))
}

#[test]
fn it_sings_as_loud_as_its_documentation_says() {
    for (resonance, level) in [(1.05, 0.11), (1.25, 0.21)] {
        for cutoff in [110.0, 1_000.0, 5_000.0] {
            let sung = loudest(&ring(cutoff, resonance));
            assert!(
                (sung - level).abs() < 0.01,
                "{sung} at {resonance} and {cutoff} Hz"
            );
        }
    }
}

/// Above a resonance of 1 a click is enough, and it sings at the cutoff for as long as one likes. Below, it dies away.
#[test]
fn from_a_resonance_of_1_it_sings_at_its_cutoff() {
    for cutoff in [110.0, 1_000.0, 5_000.0] {
        let sings = ring(cutoff, 1.1);
        let turns = sings
            .windows(2)
            .filter(|two| two[0] < 0.0 && two[1] >= 0.0)
            .count() as f32;
        assert!(
            (turns / cutoff - 1.0).abs() < 0.01,
            "{turns} Hz, not {cutoff}"
        );
        assert!(
            (0.05..1.0).contains(&loudest(&sings)),
            "{cutoff}: {}",
            loudest(&sings)
        );
        assert!(loudest(&ring(cutoff, 0.9)) < 1e-4);
    }
}

#[test]
fn a_sample_rate_that_makes_no_sense_gives_numbers_all_the_same() {
    for rate in [0.0, -48_000.0, 1.0, f32::NAN] {
        let (output, next) = ladder_step(LadderState::REST, 1.0, 1_000.0, 1.0, rate);
        assert!(output.low_12.is_finite() && output.low_24.is_finite());
        assert!(next.stages.iter().all(|stage| stage.is_finite()), "{rate}");
    }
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
