//! A tone that dies away, next to the same one on paper.

use prime_signal::{RingState, fade_factor, ring_step, ring_tuned_step, ring_tuning};
use proptest::prelude::*;
use random_numbers::numbers;
use std::f64::consts::TAU;

const RATE: f32 = 48_000.0;

/// What is heard after one hit.
fn hit(freq: f32, seconds: f32, samples: usize) -> Vec<f32> {
    let tuning = ring_tuning(freq, seconds, RATE);
    (0..samples)
        .scan(RingState::REST, |state, n| {
            let (out, next) = ring_tuned_step(*state, if n == 0 { 1.0 } else { 0.0 }, tuning);
            *state = next;
            Some(out)
        })
        .collect()
}

fn on_paper(freq: f32, seconds: f32, n: usize) -> f64 {
    let at = n as f64 / f64::from(RATE);
    (TAU * f64::from(freq) * at).sin() * 10.0_f64.powf(-3.0 * at / f64::from(seconds))
}

#[test]
fn a_fade_is_a_thousandth_after_its_length_and_a_tenth_after_a_third() {
    assert!((fade_factor(2.0, 2.0) - 0.001).abs() < 1e-8);
    assert!((fade_factor(3.0, 1.0) - 0.1).abs() < 1e-7);
}

#[test]
fn a_fade_of_a_minute_is_about_as_long_when_taken_sample_by_sample() {
    let each = fade_factor(60.0, RATE.recip());
    let end = (0..60 * 48_000).fold(1.0_f32, |level, _| level * each);
    let decibels = 20.0 * end.log10();
    assert!((decibels + 60.0).abs() < 1.2, "{decibels} dB");
}

#[test]
fn a_fade_without_length_leaves_nothing_and_no_time_leaves_all() {
    for length in [0.0, -1.0, f32::NAN] {
        assert_eq!(fade_factor(length, 0.1).to_bits(), 0.0_f32.to_bits());
        assert_eq!(fade_factor(length, 0.0).to_bits(), 1.0_f32.to_bits());
    }
    assert_eq!(fade_factor(2.0, -1.0).to_bits(), 1.0_f32.to_bits());
    assert_eq!(fade_factor(f32::INFINITY, 1.0).to_bits(), 1.0_f32.to_bits());
}

#[test]
fn a_hit_is_a_sine_that_fades_as_on_paper() {
    for (freq, seconds) in [
        (30.0, 8.0),
        (440.0, 0.05),
        (440.0, 2.0),
        (3_000.0, 1.0),
        (15_000.0, 0.5),
    ] {
        let sound = hit(freq, seconds, 48_000);
        let furthest = sound
            .iter()
            .enumerate()
            .map(|(n, &y)| (f64::from(y) - on_paper(freq, seconds, n)).abs())
            .fold(0.0, f64::max);
        assert!(
            furthest < 1e-3,
            "{furthest} at {freq} Hz for {seconds} seconds"
        );
    }
}

/// Within the 2% of the documentation, which are 1.2 dB at the end.
#[test]
fn a_ring_of_a_minute_is_about_as_long_as_it_should_be() {
    for freq in [27.5_f32, 440.0, 1_234.5, 10_000.0, 20_000.0] {
        let tuning = ring_tuning(freq, 60.0, RATE);
        let struck = RingState {
            sine: 0.0,
            cosine: 1.0,
        };
        let end = (0..60 * 48_000).fold(struck, |state, _| ring_tuned_step(state, 0.0, tuning).1);
        let decibels = 20.0 * end.sine.hypot(end.cosine).log10();
        assert!((decibels + 60.0).abs() < 1.2, "{decibels} dB at {freq} Hz");
    }
}

#[test]
fn a_hit_while_it_rings_adds_to_what_is_there() {
    let tuning = ring_tuning(200.0, 1.0, RATE);
    let ringing = (0..500).fold(
        RingState {
            sine: 0.0,
            cosine: 1.0,
        },
        |state, _| ring_tuned_step(state, 0.0, tuning).1,
    );
    let (before, _) = ring_tuned_step(ringing, 0.0, tuning);
    let (at_the_hit, _) = ring_tuned_step(ringing, 1.0, tuning);
    assert_eq!(before.to_bits(), at_the_hit.to_bits());

    let after = |state, input| {
        let (_, next) = ring_tuned_step(state, input, tuning);
        (0..300).fold(next, |state, _| ring_tuned_step(state, 0.0, tuning).1)
    };
    let both = after(ringing, 1.0);
    let sum = after(ringing, 0.0).sine + after(RingState::REST, 1.0).sine;
    assert!((both.sine - sum).abs() < 1e-5);
}

#[test]
fn a_tone_at_its_pitch_makes_it_ring_as_loud_as_its_documentation_says() {
    let (freq, seconds) = (440.0_f32, 0.5_f32);
    let tuning = ring_tuning(freq, seconds, RATE);
    let end = (0..48_000_u16).fold(RingState::REST, |state, n| {
        // 11 of its turns are 1,200 samples.
        let turn = f32::from(n % 1_200) * freq / RATE;
        let input = (std::f32::consts::TAU * turn.fract()).sin();
        ring_tuned_step(state, input, tuning).1
    });
    let times = end.sine.hypot(end.cosine) / (seconds * RATE);
    assert!((times - 0.07).abs() < 0.005, "{times}");
}

#[test]
fn without_length_it_is_silent() {
    let (out, next) = ring_step(RingState::REST, 1.0, 440.0, 0.0, RATE);
    assert_eq!((out, next), (0.0, RingState::REST));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    #[test]
    fn two_short_fades_are_one_long_one(length in numbers(0.01_f32..20.0), a in numbers(0.0_f32..2.0), b in numbers(0.0_f32..2.0)) {
        let both = fade_factor(length, a) * fade_factor(length, b);
        prop_assert!((both - fade_factor(length, a + b)).abs() < 1e-5);
    }

    /// Whatever the settings do from one sample to the next, it never gets louder by itself.
    #[test]
    fn it_only_fades_however_its_settings_move(settings in prop::collection::vec((numbers(-10_000.0_f32..60_000.0), numbers(-1.0_f32..60.0)), 1..200)) {
        let mut state = RingState { sine: 0.6, cosine: 0.8 };
        for (freq, seconds) in settings {
            let before = state.sine.hypot(state.cosine);
            let (out, next) = ring_step(state, 0.0, freq, seconds, RATE);
            prop_assert!(out.is_finite() && next.sine.hypot(next.cosine) <= before * (1.0 + 1e-6));
            state = next;
        }
    }

    #[test]
    fn odd_settings_give_numbers_all_the_same(freq in prop::num::f32::ANY, seconds in prop::num::f32::ANY, rate in prop::num::f32::ANY) {
        let (out, next) = ring_step(RingState { sine: 0.5, cosine: 0.5 }, 1.0, freq, seconds, rate);
        prop_assert!(out.is_finite() && next.sine.is_finite() && next.cosine.is_finite());
        prop_assert!(next.sine.hypot(next.cosine) < 1.6);
    }
}
