//! Every function for many numbers, next to what it was. The TypeScript package is tested with the same file.

use prime_signal::{SvfState, deadzone, high_pass, low_pass, smoothdamp, spring, svf_step};
use reference_values::{Case, cases, check};
use std::collections::BTreeMap;
use std::path::Path;

fn pair((a, b): (f32, f32)) -> Vec<f32> {
    vec![a, b]
}

#[test]
fn the_results_are_what_they_were() {
    let some = |function: fn([f32; 5]) -> Vec<f32>| -> Vec<Case> { cases(32, 0.0, 2.0, function) };
    let now = BTreeMap::from([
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
    ]);
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
