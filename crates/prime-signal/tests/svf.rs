//! The resonant filter against its textbook response.

use prime_signal::{SvfOutput, SvfState, svf_step};
use std::f32::consts::{FRAC_1_SQRT_2, TAU};

const SAMPLE_RATE: f32 = 48_000.0;

/// Level of a sine after the filter has settled, relative to the input.
#[expect(
    clippy::cast_possible_truncation,
    reason = "rounds to the nearest `f32`"
)]
fn gain(hz: f32, cutoff: f32, q: f32, pick: fn(SvfOutput) -> f32) -> f32 {
    let samples = 48_000;
    let power = (0..samples)
        .fold((SvfState::REST, 0.0_f64), |(state, sum), n| {
            let input = (TAU * (hz * n as f32 / SAMPLE_RATE).fract()).sin();
            let (output, next) = svf_step(state, input, cutoff, q, SAMPLE_RATE);
            let level = if n >= samples / 2 {
                f64::from(pick(output))
            } else {
                0.0
            };
            (next, sum + level * level)
        })
        .1;
    (4.0 * power / f64::from(samples)).sqrt() as f32
}

fn db(gain: f32) -> f32 {
    20.0 * gain.log10()
}

#[test]
fn low_pass_keeps_lows_and_falls_12_db_per_octave() {
    let low = |hz| db(gain(hz, 1_000.0, FRAC_1_SQRT_2, |out| out.low));
    assert!(low(100.0).abs() < 0.1);
    assert!(
        (low(1_000.0) + 3.0).abs() < 0.1,
        "at cutoff: {}",
        low(1_000.0)
    );
    let slope = low(4_000.0) - low(2_000.0);
    assert!((-13.0..-11.0).contains(&slope), "slope {slope}");
}

#[test]
fn high_pass_mirrors_the_low_pass() {
    let high = |hz| db(gain(hz, 1_000.0, FRAC_1_SQRT_2, |out| out.high));
    assert!(high(8_000.0).abs() < 0.1);
    assert!((high(1_000.0) + 3.0).abs() < 0.1);
    assert!(high(100.0) < -39.0);
}

#[test]
fn resonance_lifts_the_cutoff_by_q() {
    for q in [1.0, 4.0, 12.0] {
        let peak = gain(1_000.0, 1_000.0, q, |out| out.low);
        assert!((peak / q - 1.0).abs() < 0.02, "q {q}: {peak}");
    }
}

#[test]
fn outputs_add_back_up_to_the_input() {
    let q = 3.0;
    let (out, _) = svf_step(
        SvfState {
            band: 0.2,
            low: -0.4,
        },
        0.7,
        500.0,
        q,
        SAMPLE_RATE,
    );
    assert!((out.low + out.band / q + out.high - 0.7).abs() < 1e-6);
}

#[test]
fn stays_stable_while_the_cutoff_jumps_every_sample() {
    let peak = (0..96_000)
        .fold((SvfState::REST, 0.0_f32), |(state, peak), n| {
            let input = if (n / 200) % 2 == 0 { 1.0 } else { -1.0 };
            let cutoff = if n % 2 == 0 { 40.0 } else { 12_000.0 };
            let (out, next) = svf_step(state, input, cutoff, 10.0, SAMPLE_RATE);
            (next, peak.max(out.low.abs()))
        })
        .1;
    assert!(peak.is_finite() && peak < 20.0, "peak {peak}");
}

#[test]
fn accepts_settings_outside_the_usual_range() {
    for (cutoff, q) in [(-10.0, 1.0), (0.0, 0.0), (90_000.0, 1.0), (1_000.0, -5.0)] {
        let end = (0..1_000).fold(SvfState::REST, |state, _| {
            svf_step(state, 1.0, cutoff, q, SAMPLE_RATE).1
        });
        assert!(
            end.low.is_finite() && end.band.is_finite(),
            "cutoff {cutoff}, q {q}"
        );
    }
}

#[test]
fn silence_in_gives_silence_out() {
    let (out, next) = svf_step(SvfState::REST, 0.0, 1_000.0, 1.0, SAMPLE_RATE);
    assert_eq!(
        (out.low, out.band, out.high, next),
        (0.0, 0.0, 0.0, SvfState::REST)
    );
}
