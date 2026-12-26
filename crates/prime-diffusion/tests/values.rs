//! Every function for many numbers, next to what it was. The TypeScript package is tested with the same file.

use prime_diffusion::*;
use reference_values::{Case, cases, check};
use std::collections::BTreeMap;
use std::path::Path;

fn seeded(step: impl Fn(f32, u32) -> f32) -> Vec<Case> {
    (0_u16..24)
        .map(|n| (f32::from(n) / 4.0, n * 2_711))
        .map(|(x, seed)| (vec![x, f32::from(seed)], vec![step(x, u32::from(seed))]))
        .collect()
}

#[test]
fn the_results_are_what_they_were() {
    let now = BTreeMap::from([
        (
            "ou_step",
            cases(24, 0.0, 2.0, |[x, mu, theta, sigma, dt, w]| {
                vec![ou_step(x, mu, theta, sigma, dt, w)]
            }),
        ),
        (
            "gbm_step",
            cases(24, 0.0, 2.0, |[x, mu, sigma, dt, w]| {
                vec![gbm_step(x, mu, sigma, dt, w)]
            }),
        ),
        (
            "ou_step_seeded, 1.5, 0.7, 0.4, 0.1",
            seeded(|x, seed| ou_step_seeded(x, 1.5, 0.7, 0.4, 0.1, seed).0),
        ),
        (
            "gbm_step_seeded, 0.3, 0.4, 0.1",
            seeded(|x, seed| gbm_step_seeded(x, 0.3, 0.4, 0.1, seed).0),
        ),
    ]);
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
