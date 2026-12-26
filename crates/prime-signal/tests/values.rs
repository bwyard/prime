//! Every function for many numbers, next to what it was. The TypeScript package is tested with the same file.

use prime_signal::{deadzone, high_pass, low_pass, smoothdamp, spring};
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
    ]);
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
