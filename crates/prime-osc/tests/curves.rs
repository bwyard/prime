//! Curved envelopes, glides and the triangle.

use prime_osc::{
    AdsrParams, AdsrStage, AdsrState, adsr_curve_step, adsr_step, exp_curve, glide, lfo_triangle,
    osc_step, triangle_step,
};
use std::f64::consts::{PI, TAU};

const DT: f32 = 0.001;
const PARAMS: AdsrParams = AdsrParams {
    attack: 0.1,
    decay: 0.2,
    sustain: 0.4,
    release: 0.1,
};

/// The envelope sample by sample, held for `held` steps.
fn envelope(
    step: impl Fn(AdsrState, bool) -> (f32, AdsrState),
    held: usize,
    steps: usize,
) -> Vec<f32> {
    (0..steps)
        .scan(AdsrState::IDLE, |state, n| {
            let (value, next) = step(*state, n < held);
            *state = next;
            Some(value)
        })
        .collect()
}

fn curved(bend: f32) -> Vec<f32> {
    envelope(
        |state, gate| adsr_curve_step(state, &PARAMS, bend, gate, DT),
        400,
        600,
    )
}

#[test]
fn a_curve_runs_from_nothing_to_all_and_is_a_line_without_bend() {
    for bend in [0.0, 0.5, 3.0, 7.0, 40.0] {
        assert_eq!(exp_curve(0.0, bend), 0.0);
        assert!((exp_curve(1.0, bend) - 1.0).abs() < 1e-6);
        assert_eq!(
            (exp_curve(-1.0, bend), exp_curve(2.0, bend)),
            (0.0, exp_curve(1.0, bend))
        );
    }
    assert_eq!([0.1, 0.5, 0.7].map(|t| exp_curve(t, 0.0)), [0.1, 0.5, 0.7]);
    // A very small bend must not lose its digits.
    assert!((exp_curve(0.3, 1e-4) - 0.3).abs() < 1e-4);
}

#[test]
fn a_curve_loses_the_same_share_in_equal_times() {
    let left = |t: f32| 1.0 - exp_curve(t, 5.0) + (-5.0_f32).exp() / (1.0 - (-5.0_f32).exp());
    for t in [0.0, 0.2, 0.4, 0.6] {
        assert!(
            (left(t + 0.2) / left(t) - (-1.0_f32).exp()).abs() < 1e-4,
            "from {t}"
        );
    }
}

#[test]
fn an_envelope_without_bend_is_the_plain_one() {
    assert_eq!(
        curved(0.0),
        envelope(|state, gate| adsr_step(state, &PARAMS, gate, DT), 400, 600)
    );
}

#[test]
fn bend_changes_the_falls_and_not_the_times() {
    let (bent, plain) = (curved(5.0), curved(0.0));
    assert_eq!(bent[..100], plain[..100], "attack");
    for n in 101..298 {
        assert!(
            bent[n] < plain[n] && bent[n] >= bent[n + 1] && bent[n] >= 0.4,
            "decay at {n}"
        );
    }
    assert_eq!(bent[300..400], plain[300..400], "sustain");
    for n in 402..498 {
        assert!(bent[n] < plain[n] && bent[n] > 0.0, "release at {n}");
    }
    assert_eq!(bent[501..], plain[501..], "silence");
}

#[test]
fn a_note_let_go_while_falling_releases_from_where_it_is() {
    let heard = envelope(
        |state, gate| adsr_curve_step(state, &PARAMS, 5.0, gate, DT),
        150,
        200,
    );
    assert!((heard[150] - heard[149]).abs() < 0.02);
    let (_, state) = adsr_curve_step(AdsrState::IDLE, &PARAMS, 5.0, false, DT);
    assert_eq!(state.stage, AdsrStage::Done);
}

#[test]
fn a_glide_moves_by_equal_intervals() {
    let pitches = [0.0, 0.25, 0.5, 0.75, 1.0].map(|t| glide(100.0, 1_600.0, t));
    for (pitch, expected) in pitches.iter().zip([100.0, 200.0, 400.0, 800.0, 1_600.0]) {
        assert!((pitch / expected - 1.0).abs() < 1e-5, "{pitches:?}");
    }
    assert!((glide(400.0, 100.0, 0.5) - 200.0).abs() < 1e-3);
    assert_eq!(
        (glide(100.0, 200.0, -3.0), glide(100.0, 200.0, 9.0)),
        (100.0, 200.0)
    );
}

#[test]
fn a_glide_from_or_to_nothing_stays_finite() {
    for (from, to) in [(0.0, 100.0), (100.0, 0.0), (0.0, 0.0), (-50.0, 100.0)] {
        assert!(glide(from, to, 0.5).is_finite(), "{from} to {to}");
    }
}

const SAMPLE_RATE: f32 = 48_000.0;
const LENGTH: usize = 4_800;

fn run(step: impl Fn(f32) -> (f32, f32)) -> Vec<f32> {
    (0..LENGTH)
        .scan(0.0, |phase, _| {
            let (sample, next) = step(*phase);
            *phase = next;
            Some(sample)
        })
        .collect()
}

/// Level of a multiple of 10 Hz.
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

#[test]
fn a_triangle_has_the_harmonics_of_a_triangle() {
    let signal = run(|phase| triangle_step(phase, 100.0, SAMPLE_RATE));
    for harmonic in [1_usize, 3, 5, 7, 9] {
        let expected = 8.0 / (PI * harmonic as f64).powi(2);
        let measured = level(&signal, 10 * harmonic);
        assert!(
            (measured / expected - 1.0).abs() < 0.01,
            "harmonic {harmonic}: {measured} vs {expected}"
        );
        assert!(level(&signal, 10 * (harmonic + 1)) < 1e-4);
    }
}

#[test]
fn a_high_triangle_has_far_fewer_false_tones_than_the_plain_shape() {
    let worst = |signal: &[f32]| {
        (1..2_400)
            .filter(|bin| bin % 353 != 0)
            .map(|bin| level(signal, bin))
            .fold(0.0, f64::max)
    };
    let smooth = worst(&run(|phase| triangle_step(phase, 3_530.0, SAMPLE_RATE)));
    let plain = worst(&run(|phase| {
        osc_step(phase, 3_530.0, SAMPLE_RATE, lfo_triangle)
    }));
    assert!(smooth < plain / 5.0, "{smooth} vs {plain}");
}

#[test]
fn a_triangle_stays_bounded_at_extreme_pitches() {
    for hz in [-100.0, 0.0, 20.0, 12_000.0, 23_999.0, 90_000.0] {
        assert!(
            run(|phase| triangle_step(phase, hz, SAMPLE_RATE))
                .iter()
                .all(|x| x.abs() <= 1.0),
            "{hz}"
        );
    }
}
