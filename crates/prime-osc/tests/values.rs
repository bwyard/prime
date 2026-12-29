//! The waves and the envelope for many numbers, next to what they were. The TypeScript package is tested with the same
//! file.

use prime_osc::*;
use reference_values::{Case, cases, check};
use std::collections::BTreeMap;
use std::path::Path;

fn wave(shape: fn(f32) -> f32) -> Vec<Case> {
    cases(24, -1.0, 2.0, |[phase]| vec![shape(phase)])
}

fn pair((a, b): (f32, f32)) -> Vec<f32> {
    vec![a, b]
}

/// Ten steps of a tenth of a second: six held and four let go.
fn envelope(
    [attack, decay, sustain, release]: [f32; 4],
    step: impl Fn(AdsrState, &AdsrParams, bool) -> (f32, AdsrState),
) -> Vec<f32> {
    let params = AdsrParams {
        attack,
        decay,
        sustain,
        release,
    };
    (0..10)
        .scan(AdsrState::IDLE, |state, n| {
            let (value, next) = step(*state, &params, n < 6);
            *state = next;
            Some([value, next.elapsed])
        })
        .flatten()
        .collect()
}

/// Six steps held, some let go, and three after it was started again.
fn restarted([attack, decay, sustain, release, bend, let_go]: [f32; 6]) -> Vec<f32> {
    let params = AdsrParams {
        attack,
        decay,
        sustain,
        release,
    };
    let step = |state, gate| adsr_curve_step(state, &params, bend * 14.0, gate, 0.1);
    let steps = if let_go < 0.25 { 1 } else { 3 };
    let before = (0..6 + steps).fold(AdsrState::IDLE, |state, n| step(state, n < 6).1);
    let start = adsr_restart(before, &params, bend * 14.0);
    let after = (0..3).scan(start, |state, _| {
        let (value, next) = step(*state, true);
        *state = next;
        Some(value)
    });
    [start.value, start.elapsed]
        .into_iter()
        .chain(after)
        .collect()
}

fn jumps() -> Vec<(&'static str, Vec<Case>)> {
    vec![
        (
            "jump_rounding",
            cases(48, 0.0, 1.0, |[phase, at, height, step]| {
                vec![jump_rounding(
                    phase,
                    at,
                    height * 4.0 - 2.0,
                    step * 0.5 - 0.05,
                )]
            }),
        ),
        (
            "centered_pulse_step, 100",
            cases(48, 0.0, 1.0, |[phase, freq, width]| {
                pair(centered_pulse_step(phase, freq * 60.0 - 5.0, 100.0, width))
            }),
        ),
        (
            "adsr_level",
            cases(48, 0.0, 1.0, |[value, elapsed, release, bend]| {
                let params = AdsrParams {
                    attack: 0.1,
                    decay: 0.1,
                    sustain: 0.7,
                    release,
                };
                [AdsrStage::Decay, AdsrStage::Release]
                    .map(|stage| {
                        adsr_level(
                            AdsrState {
                                stage,
                                value,
                                elapsed,
                            },
                            &params,
                            bend * 7.0,
                        )
                    })
                    .to_vec()
            }),
        ),
        (
            "sync_pulse_step, 100",
            cases(48, 0.0, 1.0, |[phase, freq, ratio, width]| {
                pair(sync_pulse_step(
                    phase,
                    freq * 60.0 - 5.0,
                    ratio * 8.0,
                    100.0,
                    width,
                ))
            }),
        ),
    ]
}

#[test]
fn the_results_are_what_they_were() {
    let now = BTreeMap::from([
        ("lfo_sine", wave(lfo_sine)),
        ("lfo_triangle", wave(lfo_triangle)),
        ("lfo_sawtooth", wave(lfo_sawtooth)),
        ("lfo_cosine", wave(lfo_cosine)),
        (
            "osc_step, 100",
            cases(24, 0.0, 1.0, |[phase, freq]| {
                let (value, next) = osc_step(phase, freq * 40.0, 100.0, lfo_sine);
                vec![value, next]
            }),
        ),
        (
            "adsr_step, 0.1",
            cases(24, 0.0, 0.5, |given| {
                envelope(given, |state, params, gate| {
                    adsr_step(state, params, gate, 0.1)
                })
            }),
        ),
        // From below 0 to above half the sample rate.
        (
            "saw_step, 100",
            cases(48, 0.0, 1.0, |[phase, freq]| {
                pair(saw_step(phase, freq * 60.0 - 5.0, 100.0))
            }),
        ),
        (
            "pulse_step, 100",
            cases(48, 0.0, 1.0, |[phase, freq, width]| {
                pair(pulse_step(phase, freq * 60.0 - 5.0, 100.0, width))
            }),
        ),
        (
            "triangle_step, 100",
            cases(48, 0.0, 1.0, |[phase, freq]| {
                pair(triangle_step(phase, freq * 60.0 - 5.0, 100.0))
            }),
        ),
        (
            "sync_saw_step, 100",
            cases(48, 0.0, 1.0, |[phase, freq, ratio]| {
                pair(sync_saw_step(phase, freq * 60.0 - 5.0, ratio * 8.0, 100.0))
            }),
        ),
        (
            "note_to_freq",
            cases(24, 0.0, 1.0, |[note]| vec![note_to_freq(note * 100.0)]),
        ),
        (
            "semitones_to_ratio",
            cases(24, -48.0, 48.0, |[semitones]| {
                vec![semitones_to_ratio(semitones)]
            }),
        ),
        (
            "freq_to_note",
            cases(24, 0.0, 1.0, |[freq]| vec![freq_to_note(freq * 1_000.0)]),
        ),
        (
            "exp_curve",
            cases(48, -0.25, 1.25, |[t, bend]| vec![exp_curve(t, bend)]),
        ),
        (
            "exp_curve, 10",
            cases(24, 0.0, 1.0, |[t, bend]| vec![exp_curve(t, bend * 10.0)]),
        ),
        (
            "glide",
            cases(48, -0.25, 1.25, |[from, to, t]| {
                vec![glide(from * 1_000.0, to * 1_000.0, t)]
            }),
        ),
        (
            "adsr_curve_step, 0.1",
            cases(48, 0.0, 0.5, |[attack, decay, sustain, release, bend]| {
                envelope([attack, decay, sustain, release], |state, params, gate| {
                    adsr_curve_step(state, params, bend * 14.0, gate, 0.1)
                })
            }),
        ),
        ("adsr_restart, 0.1", cases(48, 0.0, 0.5, restarted)),
    ]);
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now.into_iter().chain(jumps()).collect(),
    );
}
