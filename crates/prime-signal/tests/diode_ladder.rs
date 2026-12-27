//! The diode ladder against the response that its circuit has on paper.

use prime_signal::{DiodeLadderState, diode_ladder_step};
use proptest::prelude::*;
use random_numbers::numbers;
use std::f64::consts::{PI, SQRT_2, TAU};

const RATE: f32 = 48_000.0;

fn heard(
    input: impl Fn(u32) -> f32,
    cutoff: f32,
    resonance: f32,
    rate: f32,
    samples: u32,
) -> Vec<f32> {
    (0..samples)
        .scan(DiodeLadderState::REST, |state, n| {
            let (output, next) = diode_ladder_step(*state, input(n), cutoff, resonance, rate);
            *state = next;
            Some(output)
        })
        .collect()
}

/// How much louder a quiet sine comes out, once the filter has settled.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the filter takes f32 samples"
)]
fn gain(hz: f64, cutoff: f32, resonance: f32) -> f64 {
    let level = 1e-3;
    let sine = |n: u32| (level * (TAU * (hz * f64::from(n) / 48_000.0).fract()).sin()) as f32;
    let power: f64 = heard(sine, cutoff, resonance, RATE, 48_000)
        .iter()
        .skip(24_000)
        .map(|out| f64::from(*out).powi(2))
        .sum();
    (2.0 * power / 24_000.0).sqrt() / level
}

/// The size of 1 / (½ s⁴ + 4 s³ + 10 s² + 8 s + 1 + k) at s = i √2 w, where w is bent as the integration bends it.
fn on_paper(hz: f64, cutoff: f64, resonance: f64) -> f64 {
    let warped = |hz: f64| (PI * hz / 48_000.0).tan();
    let w = warped(hz) / warped(cutoff);
    let real = 2.0 * w.powi(4) - 20.0 * w * w + 1.0 + 17.0 * resonance;
    let other = 8.0 * SQRT_2 * (w - w.powi(3));
    real.hypot(other).recip()
}

#[test]
fn a_quiet_sound_is_filtered_as_on_paper() {
    for (cutoff, resonance) in [(1_000.0, 0.0), (1_000.0, 0.5), (300.0, 0.9), (9_000.0, 0.7)] {
        for hz in [50.0, 300.0, 900.0, 1_000.0, 2_000.0, 8_000.0] {
            let (heard, paper) = (
                gain(hz, cutoff, resonance),
                on_paper(hz, f64::from(cutoff), f64::from(resonance)),
            );
            assert!(
                (heard - paper).abs() < 0.005 * paper + 2e-5,
                "{hz} Hz through {cutoff}, {resonance}: {heard}, not {paper}"
            );
        }
    }
}

#[test]
fn far_above_its_cutoff_it_falls_by_24_decibels_in_each_octave() {
    let fall = 20.0 * (gain(2_000.0, 50.0, 0.0) / gain(1_000.0, 50.0, 0.0)).log10();
    assert!((-25.0..-23.0).contains(&fall), "{fall}");
}

/// Above a resonance of 1 a click is enough, and it sings at the cutoff for as long as one likes. Below, it dies away.
#[test]
fn from_a_resonance_of_1_it_sings_at_its_cutoff() {
    let click = |n: u32| if n == 0 { 1.0 } else { 0.0 };
    let loudest = |sound: &[f32]| sound.iter().fold(0.0_f32, |most, x| most.max(x.abs()));
    for cutoff in [110.0, 1_000.0, 5_000.0] {
        let ring = |resonance: f32| heard(click, cutoff, resonance, RATE, 96_000).split_off(48_000);
        let sings = ring(1.1);
        let turns = sings
            .windows(2)
            .filter(|two| two[0] < 0.0 && two[1] >= 0.0)
            .count() as f32;
        assert!(
            (turns / cutoff - 1.0).abs() < 0.01,
            "{turns} Hz, not {cutoff}"
        );
        let level = loudest(&sings);
        assert!((0.01..1.0).contains(&level), "{cutoff}: {level}");
        assert!(loudest(&ring(0.9)) < 1e-4);
    }
}

#[test]
fn a_sample_rate_that_makes_no_sense_gives_numbers_all_the_same() {
    for rate in [0.0, -48_000.0, 1.0, f32::NAN] {
        let (output, next) = diode_ladder_step(DiodeLadderState::REST, 1.0, 1_000.0, 1.0, rate);
        assert!(output.is_finite(), "{rate}");
        assert!(next.stages.iter().all(|stage| stage.is_finite()), "{rate}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// With everything turned at every sample.
    #[test]
    fn it_never_runs_away(loud in numbers(0.0_f32..100.0), low in numbers(-10.0_f32..12_000.0), high in numbers(-10.0_f32..12_000.0), resonance in numbers(-1.0_f32..3.0)) {
        let mut state = DiodeLadderState::REST;
        for n in 0..2_000_u16 {
            let input = if n % 37 < 18 { loud } else { -loud };
            let cutoff = if n % 3 == 0 { low } else { high };
            let (output, next) = diode_ladder_step(state, input, cutoff, resonance, RATE);
            prop_assert!(output.abs() <= 1.001, "{output}");
            state = next;
        }
    }

    #[test]
    fn it_stays_finite_up_to_half_the_sample_rate(loud in numbers(0.0_f32..100.0), cutoff in numbers(12_000.0_f32..100_000.0), resonance in numbers(0.0_f32..3.0)) {
        let mut state = DiodeLadderState::REST;
        for n in 0..2_000_u16 {
            let (output, next) = diode_ladder_step(state, if n % 2 == 0 { loud } else { -loud }, cutoff, resonance, RATE);
            prop_assert!(output.abs() < 20.0, "{output}");
            state = next;
        }
    }
}
