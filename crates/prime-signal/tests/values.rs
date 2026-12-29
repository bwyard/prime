//! Every function for many numbers, next to what it was. The TypeScript package is tested with the same file.

use prime_signal::*;
use reference_values::{Case, cases, check};
use std::path::Path;

fn pair((a, b): (f32, f32)) -> Vec<f32> {
    vec![a, b]
}

fn ladders() -> Vec<(&'static str, Vec<Case>)> {
    vec![
        (
            "ladder_tuning, 100",
            cases(32, -0.5, 1.0, |[cutoff, resonance]| {
                let tuning = ladder_tuning(cutoff * 60.0, resonance * 1.5, 100.0);
                vec![tuning.pass, tuning.hold, tuning.feedback, tuning.share]
            }),
        ),
        (
            "ladder_step, 100",
            cases(48, -0.5, 1.0, |[s1, s2, s4, input, cutoff, resonance]| {
                let state = LadderState {
                    stages: [s1, s2, 0.25, s4],
                };
                let (out, next) =
                    ladder_step(state, input * 4.0, cutoff * 60.0, resonance * 1.5, 100.0);
                [vec![out.low_12, out.low_24], next.stages.to_vec()].concat()
            }),
        ),
        // A click, and then the ladder ringing by itself.
        (
            "ladder_step, 48000",
            cases(24, 0.0, 1.0, |[cutoff, resonance]| {
                (0..64)
                    .scan(LadderState::REST, |state, n| {
                        let input = if n == 0 { 1.0 } else { 0.0 };
                        let cutoff = cutoff * 10_000.0 + 20.0;
                        let (out, next) =
                            ladder_step(*state, input, cutoff, resonance * 1.25, 48_000.0);
                        *state = next;
                        Some([out.low_12, out.low_24])
                    })
                    .skip(48)
                    .step_by(8)
                    .flatten()
                    .collect()
            }),
        ),
        (
            "diode_ladder_tuning, 100",
            cases(32, -0.5, 1.0, |[cutoff, resonance]| {
                let tuning = diode_ladder_tuning(cutoff * 60.0, resonance * 1.5, 100.0);
                [
                    tuning.pass.to_vec(),
                    tuning.hold.to_vec(),
                    vec![tuning.feedback, tuning.share],
                ]
                .concat()
            }),
        ),
        (
            "diode_ladder_step, 100",
            cases(48, -0.5, 1.0, |[s1, s2, s4, input, cutoff, resonance]| {
                let state = DiodeLadderState {
                    stages: [s1, s2, 0.25, s4],
                };
                let (out, next) =
                    diode_ladder_step(state, input * 4.0, cutoff * 60.0, resonance * 1.5, 100.0);
                [vec![out], next.stages.to_vec()].concat()
            }),
        ),
        (
            "transistor_ladder_step, 100",
            cases(48, -0.5, 1.0, |[s1, s2, s4, input, cutoff, resonance]| {
                let state = LadderState {
                    stages: [s1, s2, 0.25, s4],
                };
                let (out, next) = transistor_ladder_step(
                    state,
                    input * 4.0,
                    cutoff * 60.0,
                    resonance * 1.5,
                    100.0,
                );
                [vec![out.low_12, out.low_24], next.stages.to_vec()].concat()
            }),
        ),
    ]
}

fn low_pass_and_shapes() -> Vec<(&'static str, Vec<Case>)> {
    vec![
        (
            "low_pass_coefficient",
            cases(32, -0.5, 2.0, |[time, dt]| {
                vec![low_pass_coefficient(time, dt)]
            }),
        ),
        (
            "low_pass_step",
            cases(32, -1.0, 1.0, |[previous, input, coefficient]| {
                vec![low_pass_step(previous, input, coefficient)]
            }),
        ),
        // The coefficient from below 0 to above 1, and the tone from below 0 to above half the sample rate.
        (
            "low_pass_delay, 100",
            cases(48, -0.25, 1.25, |[coefficient, freq]| {
                vec![low_pass_delay(coefficient, freq * 50.0, 100.0)]
            }),
        ),
        (
            "delay_read",
            cases(48, -0.5, 1.0, |[a, b, c, d, e, delay]| {
                vec![delay_read(&[a, b, c, d, e, 0.5], 7, delay * 5.0)]
            }),
        ),
        (
            "fold_step",
            cases(48, -1.0, 1.0, |[previous, input]| {
                vec![fold_step(previous * 4.0, input * 4.0)]
            }),
        ),
        (
            "soft_limit",
            cases(48, -2.0, 2.0, |[x, knee]| vec![soft_limit(x, knee)]),
        ),
    ]
}

fn fades_and_rings() -> Vec<(&'static str, Vec<Case>)> {
    vec![
        (
            "db_to_gain",
            cases(24, -60.0, 40.0, |[db]| vec![db_to_gain(db)]),
        ),
        (
            "fade_factor",
            cases(32, -0.5, 2.0, |[length, dt]| vec![fade_factor(length, dt)]),
        ),
        (
            "ring_tuning, 100",
            cases(32, -0.5, 1.0, |[freq, seconds]| {
                let tuning = ring_tuning(freq * 60.0, seconds, 100.0);
                vec![tuning.lost, tuning.taken]
            }),
        ),
        (
            "ring_step, 100",
            cases(48, -0.5, 1.0, |[sine, cosine, input, freq, seconds]| {
                let (out, next) = ring_step(
                    RingState { sine, cosine },
                    input,
                    freq * 60.0,
                    seconds,
                    100.0,
                );
                vec![out, next.sine, next.cosine]
            }),
        ),
    ]
}

#[test]
fn the_results_are_what_they_were() {
    let some = |function: fn([f32; 5]) -> Vec<f32>| -> Vec<Case> { cases(32, 0.0, 2.0, function) };
    let now = Vec::from([
        (
            "smoothdamp",
            some(|[at, to, velocity, time, dt]| pair(smoothdamp(at, to, velocity, time, dt))),
        ),
        (
            "spring, 0.3",
            some(|[at, velocity, to, stiffness, damping]| {
                pair(spring(at, velocity, to, stiffness, damping, 0.3))
            }),
        ),
        (
            "low_pass",
            cases(32, 0.0, 2.0, |[before, input, time, dt]| {
                vec![low_pass(before, input, time, dt)]
            }),
        ),
        (
            "high_pass",
            cases(32, 0.0, 2.0, |[before, input, time, dt]| {
                pair(high_pass(before, input, time, dt))
            }),
        ),
        (
            "deadzone",
            cases(32, -0.5, 1.25, |[value, zone, curve]| {
                vec![deadzone(value, zone, curve)]
            }),
        ),
        // The cutoff from below 0 to above half the sample rate.
        (
            "svf_step, 100",
            cases(48, -0.5, 1.0, |[band, low, input, cutoff, q]| {
                let (out, next) =
                    svf_step(SvfState { band, low }, input, cutoff * 60.0, q * 4.0, 100.0);
                vec![out.low, out.band, out.high, next.band, next.low]
            }),
        ),
        (
            "svf_step, 48000",
            cases(24, 0.0, 1.0, |[pitch, cutoff, q]| {
                (0..64)
                    .scan(SvfState::REST, |state, n| {
                        let input = if (n as f32 * pitch * 0.25).fract() < 0.5 {
                            1.0
                        } else {
                            -1.0
                        };
                        let cutoff = cutoff * 10_000.0 + 20.0;
                        let (out, next) = svf_step(*state, input, cutoff, q * 8.0 + 0.5, 48_000.0);
                        *state = next;
                        Some([out.low, out.band, out.high])
                    })
                    .skip(48)
                    .step_by(8)
                    .flatten()
                    .collect()
            }),
        ),
    ])
    .into_iter()
    .chain(ladders())
    .chain(low_pass_and_shapes())
    .chain(fades_and_rings())
    .collect();
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
