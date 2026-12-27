//! Hard sync against the same waves without rounding, and against ones worked out far finer.

#![expect(clippy::float_cmp, reason = "the values are exact")]

use prime_osc::{pulse_step, saw_step, sync_pulse_step, sync_saw_step};
use proptest::prelude::*;
use random_numbers::numbers;
use std::f64::consts::TAU;

const RATE: f32 = 48_000.0;
const LENGTH: usize = 4_800;
const BIN_HZ: usize = 10;

fn run(step: impl Fn(f32) -> (f32, f32)) -> Vec<f32> {
    (0..LENGTH)
        .scan(0.0, |phase, _| {
            let (sample, next) = step(*phase);
            *phase = next;
            Some(sample)
        })
        .collect()
}

fn level(signal: &[f32], bin: usize) -> f64 {
    let (re, im) = signal
        .iter()
        .enumerate()
        .fold((0.0, 0.0), |(re, im), (n, &x)| {
            let angle = TAU * ((bin * n) % LENGTH) as f64 / LENGTH as f64;
            let x = f64::from(x);
            (re + x * angle.cos(), im - x * angle.sin())
        });
    2.0 * re.hypot(im) / LENGTH as f64
}

/// Loudest partial below `limit` Hz that does not belong to the pitch, in decibels below the loudest that does.
fn false_tones(signal: &[f32], hz: usize, limit: usize) -> f64 {
    let loudest = |belongs: bool| {
        (1..limit / BIN_HZ)
            .filter(|bin| (bin % (hz / BIN_HZ) == 0) == belongs)
            .map(|bin| level(signal, bin))
            .fold(0.0, f64::max)
    };
    20.0 * (loudest(false) / loudest(true)).log10()
}

fn plain_saw(phase: f32, freq: f32, ratio: f32) -> (f32, f32) {
    let next = (phase + freq / RATE).fract();
    (2.0 * (next * ratio).fract() - 1.0, next)
}

fn plain_pulse(phase: f32, freq: f32, ratio: f32, width: f32) -> (f32, f32) {
    let next = (phase + freq / RATE).fract();
    let is_up = (next * ratio).fract() < width;
    (if is_up { 1.0 } else { -1.0 }, next)
}

/// Every ratio lets the slow wave start the fast one at another place.
#[test]
fn false_tones_are_far_below_those_of_the_plain_waves() {
    for (hz, ratio) in [
        (210, 2.5),
        (210, 7.3),
        (1_010, 1.27),
        (1_010, 3.05),
        (1_010, 4.98),
    ] {
        let freq = hz as f32;
        let waves = [
            (
                "saw",
                run(|p| sync_saw_step(p, freq, ratio, RATE)),
                run(|p| plain_saw(p, freq, ratio)),
            ),
            (
                "pulse",
                run(|p| sync_pulse_step(p, freq, ratio, RATE, 0.3)),
                run(|p| plain_pulse(p, freq, ratio, 0.3)),
            ),
        ];
        for (name, smooth, plain) in waves {
            let (now, before) = (
                false_tones(&smooth, hz, 10_000),
                false_tones(&plain, hz, 10_000),
            );
            println!("{name} {hz} x {ratio}: {now:.1} dB, plain {before:.1} dB");
            assert!(
                now < -60.0 && now < before - 20.0,
                "{name} {hz} x {ratio}: {now:.1}, plain {before:.1}"
            );
        }
    }
}

/// The overtones are those of the wave itself, worked out with 64 times as many samples.
#[test]
fn it_has_the_overtones_of_a_wave_that_starts_again() {
    let ratio = 2.6_f64;
    let heard = run(|p| sync_saw_step(p, 200.0, 2.6, RATE));
    for harmonic in 1..=12_u16 {
        let steps = 64 * 240;
        let (re, im) = (0..steps).fold((0.0, 0.0), |(re, im), n| {
            let phase = (f64::from(n) + 0.5) / f64::from(steps);
            let y = 2.0 * (phase * ratio).fract() - 1.0;
            let angle = TAU * f64::from(harmonic) * phase;
            (re + y * angle.cos(), im - y * angle.sin())
        });
        let wanted = 2.0 * re.hypot(im) / f64::from(steps);
        let bin = 200 / BIN_HZ * usize::from(harmonic);
        assert!(
            (level(&heard, bin) - wanted).abs() < 0.004,
            "overtone {harmonic}: {}, not {wanted}",
            level(&heard, bin)
        );
    }
}

#[test]
fn a_saw_with_sync_has_no_constant_part() {
    for ratio in [1.0, 1.3, 2.0, 2.5, 5.9] {
        let mean = run(|p| sync_saw_step(p, 200.0, ratio, RATE))
            .iter()
            .sum::<f32>()
            / LENGTH as f32;
        assert!(mean.abs() < 2e-3, "{ratio}: {mean}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    #[test]
    fn without_a_higher_ratio_it_is_the_wave_itself(phase in numbers(0.0_f32..1.0), freq in numbers(-100.0_f32..30_000.0), ratio in numbers(-1.0_f32..1.0), width in numbers(0.0_f32..1.0)) {
        let (saw, pulse) = (saw_step(phase, freq, RATE), pulse_step(phase, freq, RATE, width));
        let (synced_saw, synced_pulse) = (sync_saw_step(phase, freq, ratio, RATE), sync_pulse_step(phase, freq, ratio, RATE, width));
        prop_assert_eq!((saw.1, pulse.1), (synced_saw.1, synced_pulse.1));
        prop_assert!((saw.0 - synced_saw.0).abs() < 1e-3, "{} {}", saw.0, synced_saw.0);
        prop_assert!((pulse.0 - synced_pulse.0).abs() < 1e-3, "{} {}", pulse.0, synced_pulse.0);
    }

    #[test]
    fn it_stays_in_bounds_and_keeps_its_pitch(phase in numbers(0.0_f32..1.0), freq in numbers(-10_000.0_f32..60_000.0), ratio in numbers(-2.0_f32..5_000.0), width in numbers(-0.5_f32..1.5)) {
        for (y, next) in [sync_saw_step(phase, freq, ratio, RATE), sync_pulse_step(phase, freq, ratio, RATE, width)] {
            prop_assert!(y.is_finite() && y.abs() < 3.0, "{y}");
            prop_assert_eq!(next, saw_step(phase, freq, RATE).1);
        }
    }

    /// Between two jumps there is nothing to round.
    #[test]
    fn away_from_its_jumps_it_is_the_plain_wave(phase in numbers(0.0_f32..1.0), freq in numbers(20.0_f32..400.0), ratio in numbers(1.0_f32..8.0)) {
        let (y, next) = sync_saw_step(phase, freq, ratio, RATE);
        let reach = 2.1 * freq * ratio / RATE;
        let place = (next * ratio).fract();
        prop_assume!(place > reach && place < 1.0 - reach && (1.0 - next) * ratio > reach);
        let end = ratio - ratio.ceil() + 1.0;
        let mean = (end * end - end) / ratio;
        prop_assert!((y - (2.0 * place - 1.0 - mean)).abs() < 1e-4);
    }
}
