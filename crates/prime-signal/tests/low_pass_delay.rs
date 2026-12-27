//! The delay of the one-pole low-pass against sines that went through it, and in the loop of a string.

use prime_signal::{delay_read, low_pass_delay, low_pass_step};
use proptest::prelude::*;
use random_numbers::numbers;
use std::f64::consts::{PI, TAU};

const RATE: f32 = 48_000.0;

/// How far a tone is ahead of a sine of `hz` that starts at the first sample, from what so many samples of it have in common
/// with a sine and a cosine. They fade in and out, so that a tone that dies away gives the same wherever it is cut.
fn phase(sound: &[f32], start: usize, samples: usize, hz: f64) -> f64 {
    let (sine, cosine) = sound.iter().enumerate().skip(start).take(samples).fold(
        (0.0, 0.0),
        |(sine, cosine), (n, x)| {
            let (s, c) = (TAU * (hz * n as f64 / 48_000.0).fract()).sin_cos();
            let fade = (PI * (n - start) as f64 / samples as f64).sin().powi(2);
            let x = f64::from(*x) * fade;
            (sine + x * s, cosine + x * c)
        },
    );
    cosine.atan2(sine)
}

/// How many samples later a sine comes out, in the second second.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the filter takes f32 samples"
)]
fn measured(coefficient: f32, hz: u32) -> f64 {
    let hz = f64::from(hz);
    let sound: Vec<f32> = (0..96_000)
        .scan(0.0, |heard, n| {
            let input = (TAU * (hz * f64::from(n) / 48_000.0).fract()).sin() as f32;
            *heard = low_pass_step(*heard, input, coefficient);
            Some(*heard)
        })
        .collect();
    -phase(&sound, 48_000, 48_000, hz) / (TAU * hz / 48_000.0)
}

/// The angle of 1 / (1 − a / z), in numbers that are fine enough for the plain formula.
fn on_paper(coefficient: f32, hz: f32, rate: f32) -> f64 {
    let kept = 1.0 - f64::from(coefficient);
    let turn = TAU * f64::from(hz) / f64::from(rate);
    (kept * turn.sin()).atan2(1.0 - kept * turn.cos()) / turn
}

#[test]
fn a_sine_comes_out_as_much_later_as_it_says() {
    let mut worst = 0.0_f64;
    for coefficient in [0.001, 0.01, 0.1, 0.3, 0.5, 0.9, 1.0] {
        for hz in [20_u16, 110, 440, 1_000, 5_000, 12_000, 20_000, 23_000] {
            let said = f64::from(low_pass_delay(coefficient, f32::from(hz), RATE));
            let heard = measured(coefficient, u32::from(hz));
            let error = (said - heard).abs() / heard.max(1.0);
            worst = worst.max(error);
            assert!(
                error < 1e-5,
                "{hz} Hz through {coefficient}: {said}, not {heard}"
            );
        }
    }
    println!("off by at most {worst:e} of the delay, or of a sample");
}

/// The pitch of a string that starts as a sine, from how far its phase gets ahead of the wanted one in 1,200 samples. That
/// is enough for 20 Hz.
fn string(hz: f32, coefficient: f32, delay: f32) -> f64 {
    let turn = |n: u16| (hz * f32::from(n) / RATE).fract();
    let mut sound: Vec<f32> = (0..1_024)
        .map(|n| (std::f32::consts::TAU * turn(n)).sin())
        .collect();
    // All that was heard so far is a ring that has not gone round yet.
    let mut last = 0.0;
    for newest in 1_023..12_000 {
        last = low_pass_step(last, delay_read(&sound, newest, delay), coefficient);
        sound.push(last);
    }
    let wanted = f64::from(hz);
    let [before, after] = [6_000, 7_200].map(|start| phase(&sound, start, 4_800, wanted));
    let ahead = (after - before + PI).rem_euclid(TAU) - PI;
    wanted + ahead / TAU * 48_000.0 / 1_200.0
}

fn cents(heard: f64, wanted: f32) -> f64 {
    1_200.0 * (heard / f64::from(wanted)).log2()
}

#[test]
fn a_string_that_is_shortened_by_it_is_in_tune() {
    for (hz, coefficient) in [
        (110.0, 0.1),
        (110.0, 0.3),
        (110.0, 0.7),
        (220.0, 0.5),
        (440.0, 0.3),
        (440.0, 0.5),
        (440.0, 0.8),
        (880.0, 0.5),
        (880.0, 0.7),
    ] {
        let whole = RATE / hz - 1.0;
        let shorter = whole - low_pass_delay(coefficient, hz, RATE);
        let tuned = cents(string(hz, coefficient, shorter), hz);
        let plain = cents(string(hz, coefficient, whole), hz);
        println!("{hz} Hz through {coefficient}: {tuned:.4} cents, without it {plain:.2}");
        assert!(tuned.abs() < 0.05, "{hz} Hz, {coefficient}: {tuned} cents");
        assert!(plain < -1.0, "{hz} Hz, {coefficient}: {plain} cents");
    }
}

#[test]
fn a_tone_that_hardly_moves_is_late_by_what_is_kept_over_what_is_taken() {
    for (coefficient, delay) in [
        (1.0, 0.0),
        (0.5, 1.0),
        (0.1, 9.0),
        (1e-3, 999.0),
        (1e-6, 999_999.0),
    ] {
        for hz in [-440.0, 0.0, 1e-30, 1e-6] {
            let said = low_pass_delay(coefficient, hz, RATE);
            assert!(
                (said - delay).abs() <= 1e-6 * delay,
                "{hz} Hz through {coefficient}: {said}, not {delay}"
            );
        }
    }
}

#[test]
fn a_filter_that_stands_still_is_a_quarter_turn_late_less_half_a_sample() {
    for coefficient in [0.0, -0.5, f32::NEG_INFINITY, f32::NAN] {
        for hz in [20.0, 440.0, 10_000.0] {
            let said = low_pass_delay(coefficient, hz, RATE);
            let quarter = RATE / hz / 4.0 - 0.5;
            assert!((said - quarter).abs() < 1e-5 * quarter, "{hz} Hz: {said}");
        }
        let most = low_pass_delay(coefficient, 0.0, RATE);
        assert!((most / 1e9 - 1.0).abs() < 1e-6, "{most}");
    }
}

#[test]
fn from_a_coefficient_of_1_and_from_half_the_rate_there_is_no_delay() {
    for (coefficient, hz, rate) in [
        (1.0, 440.0, RATE),
        (1.5, 440.0, RATE),
        (f32::INFINITY, 440.0, RATE),
        (0.1, 24_000.0, RATE),
        (0.1, 90_000.0, RATE),
        (0.1, f32::INFINITY, RATE),
        // These rates count as 1.
        (0.1, 0.5, 0.0),
        (0.1, 0.5, -RATE),
        (0.1, 0.5, f32::NAN),
    ] {
        let said = low_pass_delay(coefficient, hz, rate);
        assert!(said.abs() < 1e-6, "{coefficient}, {hz}, {rate}: {said}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    /// From a coefficient of 1e-7 and a tone of 0.005 Hz.
    #[test]
    fn it_is_as_on_paper(small in numbers(-7.0_f32..0.0), low in numbers(-7.0_f32..-0.31)) {
        let (coefficient, hz) = (10.0_f32.powf(small), 10.0_f32.powf(low) * RATE);
        let (said, paper) = (f64::from(low_pass_delay(coefficient, hz, RATE)), on_paper(coefficient, hz, RATE));
        prop_assert!((said - paper).abs() < 1e-6 * paper.max(1.0), "{said}, not {paper}");
    }

    /// Any bits at all, so also numbers that are endless or none.
    #[test]
    fn it_is_a_number_whatever_goes_in(coefficient in any::<u32>(), hz in any::<u32>(), rate in any::<u32>()) {
        let [coefficient, hz, rate] = [coefficient, hz, rate].map(f32::from_bits);
        let said = low_pass_delay(coefficient, hz, rate);
        prop_assert!((-1e-6..=1.000_001e9).contains(&said), "{said}");
    }

    #[test]
    fn a_higher_tone_and_a_higher_coefficient_are_less_late(a in numbers(0.0_f32..1.0), b in numbers(0.0_f32..1.0), hz in numbers(1.0_f32..24_000.0), other in numbers(1.0_f32..24_000.0)) {
        let delay = |coefficient, hz| low_pass_delay(coefficient, hz, RATE);
        let slack = |delay: f32| 1e-6 * delay.max(1.0);
        let (more, less) = (delay(a.min(b), hz), delay(a.max(b), hz));
        prop_assert!(less <= more + slack(more), "{less}, {more}");
        let (more, less) = (delay(a, hz.min(other)), delay(a, hz.max(other)));
        prop_assert!(less <= more + slack(more), "{less}, {more}");
    }
}
