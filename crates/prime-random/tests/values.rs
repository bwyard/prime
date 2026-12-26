//! Every function for many seeds, next to what it was. The TypeScript package is tested with the same file.

use prime_random::*;
use reference_values::{Case, check};
use std::collections::BTreeMap;
use std::path::Path;

fn wave(x: f32) -> f32 {
    (1.3 * x).sin() + 0.4 * x
}

/// Seeds small enough for the file to hold them exactly.
fn seeds(draw: impl Fn(u16) -> Vec<f32>) -> Vec<Case> {
    (0_u16..24)
        .map(|n| n * 2_711)
        .map(|seed| (vec![f32::from(seed)], draw(seed)))
        .collect()
}

fn drawn(draw: impl Fn(u32) -> Vec<f32>) -> Vec<Case> {
    seeds(|seed| draw(u32::from(seed)))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the file holds 32-bit numbers"
)]
fn drawn_64(draw: impl Fn(u64) -> (f64, u64)) -> Vec<Case> {
    // The second draw shows whether the seed after the first is right.
    seeds(|seed| {
        let (one, next) = draw(u64::from(seed));
        vec![one as f32, draw(next).0 as f32]
    })
}

fn single() -> Vec<(&'static str, Vec<Case>)> {
    vec![
        ("prng_next", drawn(|s| vec![prng_next(s).0])),
        (
            "prng_range_f32, -3, 5",
            drawn(|s| vec![prng_range_f32(s, -3.0, 5.0).0]),
        ),
        (
            "prng_range_usize, 100",
            drawn(|s| vec![prng_range_usize(s, 100).0 as f32]),
        ),
        (
            "prng_bool, 0.3",
            drawn(|s| vec![f32::from(u8::from(prng_bool(s, 0.3).0))]),
        ),
        (
            "prng_next_with_entropy, 12345",
            drawn(|s| {
                let (value, next) = prng_next_with_entropy(s, 12_345);
                vec![value, prng_next(next).0]
            }),
        ),
        ("prng_next_64", drawn_64(prng_next_64)),
        (
            "prng_range_f64, -3, 5",
            drawn_64(|s| prng_range_f64(s, -3.0, 5.0)),
        ),
        ("prng_gaussian_64", drawn_64(prng_gaussian_64)),
        ("prng_gaussian", drawn(|s| vec![prng_gaussian(s).0])),
        (
            "prng_exponential, 1.7",
            drawn(|s| vec![prng_exponential(s, 1.7).0]),
        ),
        (
            "weighted_choice, 0.5, 2, 1, 3",
            drawn(|s| vec![weighted_choice(s, &[0.5, 2.0, 1.0, 3.0]).0 as f32]),
        ),
    ]
}

fn several() -> Vec<(&'static str, Vec<Case>)> {
    vec![
        (
            "prng_shuffled, 1 to 7",
            drawn(|s| prng_shuffled(s, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]).0),
        ),
        (
            "prng_gaussian_pair",
            drawn(|s| {
                let (a, b, _) = prng_gaussian_pair(s);
                vec![a, b]
            }),
        ),
        (
            "prng_disk_uniform, 2.5",
            drawn(|s| {
                let (x, y, _) = prng_disk_uniform(s, 2.5);
                vec![x, y]
            }),
        ),
        (
            "prng_annulus_uniform, 1.5, 4",
            drawn(|s| {
                let (x, y, _) = prng_annulus_uniform(s, 1.5, 4.0);
                vec![x, y]
            }),
        ),
        (
            "halton_3d",
            drawn(|s| <[f32; 3]>::from(halton_3d(s)).to_vec()),
        ),
        (
            "monte_carlo_1d, -1, 2, 20",
            drawn(|s| vec![monte_carlo_1d(s, wave, -1.0, 2.0, 20).0]),
        ),
        (
            "monte_carlo_2d, -1, 2, 1, 5, 20",
            drawn(|s| vec![monte_carlo_2d(s, |x, y| wave(x) + y, -1.0, 2.0, 1.0, 5.0, 20).0]),
        ),
        (
            "monte_carlo_1d_with_variance, -1, 2, 20",
            drawn(|s| {
                let (mean, variance, _) = monte_carlo_1d_with_variance(s, wave, -1.0, 2.0, 20);
                vec![mean, variance]
            }),
        ),
        (
            "poisson_disk_2d, 9, 7, 2.5, 12",
            drawn(|s| {
                let places = poisson_disk_2d(s, 9.0, 7.0, 2.5, 12).0;
                places.into_iter().flat_map(<[f32; 2]>::from).collect()
            }),
        ),
        (
            // From far below the table to far above it.
            "memoize_1d, 1, 3, 5, at a ten thousandth",
            drawn(|s| vec![memoize_1d(wave, 1.0, 3.0, 5)(s as f32 / 10_000.0)]),
        ),
    ]
}

#[test]
fn the_results_are_what_they_were() {
    let now = single()
        .into_iter()
        .chain(several())
        .collect::<BTreeMap<_, _>>();
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
