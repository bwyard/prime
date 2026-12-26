//! Reading a delay line, folding and limiting.

#![expect(clippy::float_cmp, reason = "the values are exact")]

use prime_signal::{delay_read, fold_step, soft_limit};
use proptest::prelude::*;
use random_numbers::numbers;
use std::f32::consts::FRAC_PI_2;

/// A ring of the last samples of a curve, and the index of the newest, which is at 0. The one before is at -1.
fn ring(length: usize, newest: usize, curve: impl Fn(f32) -> f32) -> Vec<f32> {
    (0..length)
        .map(|place| curve(-(((newest + length - place) % length) as f32)))
        .collect()
}

#[test]
fn a_short_ring_is_silent_and_the_edges_hold() {
    assert_eq!(delay_read(&[], 0, 1.0), 0.0);
    assert_eq!(delay_read(&[1.0; 3], 1, 1.0), 0.0);
    // Four samples are just enough, and leave one place to read.
    assert_eq!(delay_read(&[4.0, 3.0, 2.0, 1.0], 0, 1.0), 1.0);
    let line = ring(8, 3, |at| at);
    for (delay, heard) in [
        (-5.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (5.0, -5.0),
        (6.0, -5.0),
        (f32::INFINITY, -5.0),
        (f32::NAN, -5.0),
    ] {
        assert_eq!(delay_read(&line, 3, delay), heard, "{delay}");
    }
    assert_eq!(delay_read(&line, 3 + 8, 2.0), -2.0);
    // Just past the end is the start.
    assert_eq!(delay_read(&ring(8, 0, |at| at - 1.0), 8, 1.5), -2.5);
    assert_eq!(delay_read(&ring(8, 0, |at| at - 1.0), 0, 1.5), -2.5);
}

#[test]
fn between_the_samples_a_tone_is_hardly_changed() {
    let turn = std::f32::consts::TAU * 1_000.0 / 48_000.0;
    let tone = ring(256, 40, |at| (turn * at).sin());
    for n in 10..2_000_u16 {
        let delay = f32::from(n) / 10.0;
        assert!(
            (delay_read(&tone, 40, delay) - (-turn * delay).sin()).abs() < 1e-4,
            "{delay}"
        );
    }
}

#[test]
fn a_folder_goes_up_and_comes_back() {
    for (input, folded) in [
        (0.0, 0.0),
        (1.0, 1.0),
        (2.0, 0.0),
        (3.0, -1.0),
        (5.0, 1.0),
        (-1.0, -1.0),
    ] {
        assert!((fold_step(input, input) - folded).abs() < 1e-5, "{input}");
    }
}

/// Loudest tone below 10 kHz that is no overtone of a sine of 3,030 Hz that was folded, in decibels.
#[test]
fn folding_step_by_step_makes_fewer_false_tones_than_folding_each_sample() {
    let sine =
        |n: usize| 12.0 * (std::f32::consts::TAU * ((303 * n) % 4_800) as f32 / 4_800.0).sin();
    let false_tones = |sound: &[f32]| {
        let level = |bin: usize| {
            let (re, im) = sound
                .iter()
                .enumerate()
                .fold((0.0, 0.0), |(re, im), (n, &x)| {
                    let angle = std::f64::consts::TAU * ((bin * n) % 4_800) as f64 / 4_800.0;
                    (
                        re + f64::from(x) * angle.cos(),
                        im - f64::from(x) * angle.sin(),
                    )
                });
            re.hypot(im)
        };
        let loudest = |belongs: bool| {
            (1..1_000)
                .filter(|bin| (bin % 303 == 0) == belongs)
                .map(level)
                .fold(0.0, f64::max)
        };
        20.0 * (loudest(false) / loudest(true)).log10()
    };
    let stepped: Vec<f32> = (0..4_800)
        .map(|n| fold_step(sine(n + 4_799), sine(n)))
        .collect();
    let plain: Vec<f32> = (0..4_800).map(|n| (FRAC_PI_2 * sine(n)).sin()).collect();
    let (now, before) = (false_tones(&stepped), false_tones(&plain));
    println!("folded: {now:.1} dB, each sample alone: {before:.1} dB");
    assert!(
        now < before - 6.0,
        "{now:.1} dB, not far below {before:.1} dB"
    );
}

/// Loudest false tone below 10 kHz, in decibels below the loudest overtone, for a sine of this many times 10 Hz.
fn false_tones_of(tone: usize, sound: impl Fn(usize) -> f32) -> f64 {
    let level = |bin: usize| {
        let (re, im) = (0..4_800).fold((0.0, 0.0), |(re, im), n| {
            let angle = std::f64::consts::TAU * ((bin * n) % 4_800) as f64 / 4_800.0;
            let x = f64::from(sound(n));
            (re + x * angle.cos(), im - x * angle.sin())
        });
        re.hypot(im)
    };
    let loudest = |belongs: bool| {
        (1..1_000)
            .filter(|bin| (bin % tone == 0) == belongs)
            .map(level)
            .fold(0.0, f64::max)
    };
    20.0 * (loudest(false) / loudest(true)).log10()
}

/// The limits that the docs give for how far they can be driven.
#[test]
fn as_far_as_the_docs_say_there_are_hardly_any_false_tones() {
    let sine = |tone: usize, level: f32, n: usize| {
        level * (std::f32::consts::TAU * ((tone * n) % 4_800) as f32 / 4_800.0).sin()
    };
    for (tone, folded, limited) in [(101, 15.8, 7.9), (211, 7.5, 3.7), (401, 3.9, 1.9)] {
        let fold = false_tones_of(tone, |n| {
            fold_step(sine(tone, folded, n + 4_799), sine(tone, folded, n))
        });
        let limit = false_tones_of(tone, |n| soft_limit(sine(tone, limited, n), 0.8));
        assert!(fold < -50.0 && limit < -40.0, "{tone}0 Hz: {fold}, {limit}");
    }
}

/// What it reads goes back in, and comes round once every `delay + 1` samples.
#[test]
fn a_loop_is_one_sample_longer_than_the_delay() {
    let mut ring = [0.0; 16];
    ring[0] = 1.0;
    let heard: Vec<usize> = (1..100)
        .filter(|&n| {
            let sample = delay_read(&ring, (n - 1) % 16, 9.0);
            ring[n % 16] = sample;
            sample > 0.5
        })
        .collect();
    assert_eq!(heard, [10, 20, 30, 40, 50, 60, 70, 80, 90]);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    /// Four samples are enough to know a cubic.
    #[test]
    fn a_curve_of_the_third_degree_is_read_exactly(length in 8_usize..40, newest in 0_usize..40, share in numbers(0.0_f32..1.0), a in numbers(-1.0_f32..1.0), b in numbers(-1.0_f32..1.0), c in numbers(-1.0_f32..1.0)) {
        let curve = |at: f32| { let x = at / 10.0; ((a * x + b) * x + c) * x + 0.5 };
        let newest = newest % length;
        let delay = 1.0 + share * (length as f32 - 4.0);
        let heard = delay_read(&ring(length, newest, curve), newest, delay);
        prop_assert!((heard - curve(-delay)).abs() < 1e-3, "{heard} at {delay}");
    }

    #[test]
    fn a_fold_is_the_mean_of_the_way(before in numbers(-20.0_f32..20.0), now in numbers(-20.0_f32..20.0)) {
        let heard = fold_step(before, now);
        let steps = 2_000_u16;
        let mean = (0..steps).map(|n| (std::f64::consts::FRAC_PI_2 * f64::from(before + (now - before) * (f32::from(n) + 0.5) / f32::from(steps))).sin()).sum::<f64>() / f64::from(steps);
        prop_assert!((f64::from(heard) - mean).abs() < 1e-3, "{heard}, not {mean}");
        prop_assert!(heard.abs() <= 1.0 + 1e-6);
        prop_assert!((fold_step(-before, -now) + heard).abs() < 1e-6);
    }

    #[test]
    fn a_soft_limit_only_rises_and_never_passes_1(a in numbers(-5.0_f32..5.0), b in numbers(-5.0_f32..5.0), knee in numbers(-0.5_f32..1.5)) {
        prop_assert!(soft_limit(a.min(b), knee) <= soft_limit(a.max(b), knee) + 1e-6);
        prop_assert!(soft_limit(a, knee).abs() <= 1.0 && soft_limit(a, knee).abs() <= a.abs() + 1e-6);
        prop_assert_eq!(soft_limit(-a, knee), -soft_limit(a, knee));
        prop_assert!(a.abs() > knee || a.abs() > 1.0 || soft_limit(a, knee) == a);
        // No corner at the knee.
        let knee = knee.clamp(0.0, 0.9);
        prop_assert!((soft_limit(knee + 1e-3, knee) - (knee + 1e-3)).abs() < 1e-5);
    }
}
