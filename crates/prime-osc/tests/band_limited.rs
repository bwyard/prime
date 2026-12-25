//! The oscillators that keep false tones out.

use prime_osc::{lfo_sawtooth, lfo_square, osc_step, pulse_step, saw_step};
use std::f64::consts::TAU;

const SAMPLE_RATE: f32 = 48_000.0;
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
            (
                re + f64::from(x) * angle.cos(),
                im - f64::from(x) * angle.sin(),
            )
        });
    2.0 * re.hypot(im) / LENGTH as f64
}

/// Loudest partial under `limit_hz` that is not a multiple of the pitch, relative to the fundamental.
fn alias_db(signal: &[f32], hz: usize, limit_hz: usize) -> f64 {
    let pitch = hz / BIN_HZ;
    let worst = (1..limit_hz / BIN_HZ)
        .filter(|bin| bin % pitch != 0)
        .map(|bin| level(signal, bin))
        .fold(0.0, f64::max);
    20.0 * (worst / level(signal, pitch)).log10()
}

#[test]
fn saw_has_the_harmonics_of_a_saw() {
    let signal = run(|phase| saw_step(phase, 100.0, SAMPLE_RATE));
    for harmonic in 1..=10_u32 {
        let expected = 2.0 / (std::f64::consts::PI * f64::from(harmonic));
        let measured = level(&signal, 10 * harmonic as usize);
        assert!(
            (measured / expected - 1.0).abs() < 0.01,
            "harmonic {harmonic}: {measured} vs {expected}"
        );
    }
}

#[test]
fn square_has_only_odd_harmonics() {
    let signal = run(|phase| pulse_step(phase, 100.0, SAMPLE_RATE, 0.5));
    assert!((level(&signal, 10) - 4.0 / std::f64::consts::PI).abs() < 0.01);
    assert!(level(&signal, 20) < 1e-3);
}

#[test]
fn aliasing_is_well_below_the_plain_shapes() {
    for hz in [1_010, 1_990] {
        let freq = hz as f32;
        let saw = run(|p| saw_step(p, freq, SAMPLE_RATE));
        let plain_saw = run(|p| osc_step(p, freq, SAMPLE_RATE, lfo_sawtooth));
        let square = run(|p| pulse_step(p, freq, SAMPLE_RATE, 0.5));
        let plain_square = run(|p| osc_step(p, freq, SAMPLE_RATE, |p| lfo_square(p, 0.5)));
        for (name, smooth, plain) in [
            ("saw", &saw, &plain_saw),
            ("square", &square, &plain_square),
        ] {
            let (everywhere, before) = (alias_db(smooth, hz, 24_000), alias_db(plain, hz, 24_000));
            let below_10k = alias_db(smooth, hz, 10_000);
            assert!(
                everywhere < before - 10.0,
                "{name} at {hz}: {everywhere:.1} vs {before:.1}"
            );
            assert!(
                below_10k < -75.0,
                "{name} at {hz} below 10 kHz: {below_10k:.1}"
            );
        }
    }
}

#[test]
fn stays_in_tune_for_ten_seconds() {
    let samples = 480_000;
    let (_, wraps) = (0..samples).fold((0.0_f32, 0_u32), |(phase, wraps), _| {
        let (_, next) = saw_step(phase, 110.0, SAMPLE_RATE);
        (next, wraps + u32::from(next < phase))
    });
    assert!((1_099..=1_100).contains(&wraps), "{wraps} cycles");
}

#[test]
fn stays_bounded_at_extreme_settings() {
    for freq in [-100.0, 0.0, 20.0, 23_999.0, 90_000.0] {
        for width in [0.0, 0.5, 1.0] {
            let saw = run(|p| saw_step(p, freq, SAMPLE_RATE));
            let pulse = run(|p| pulse_step(p, freq, SAMPLE_RATE, width));
            assert!(
                saw.iter().chain(&pulse).all(|x| x.abs() <= 2.0),
                "freq {freq}, width {width}"
            );
        }
    }
}
