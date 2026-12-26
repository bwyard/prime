//! The noise at many places, next to what it was. The TypeScript package is tested with the same file.

use prime_noise::{
    curl_2d, curl_3d, domain_warp_2d, domain_warp_3d, fbm_2d, fbm_3d, perlin_2d, perlin_3d,
    simplex_2d, simplex_3d, value_noise_2d, value_noise_3d, worley_2d,
};
use reference_values::{Case, check, places};
use std::collections::BTreeMap;
use std::path::Path;

fn flat(noise: impl Fn(f32, f32) -> Vec<f32>) -> Vec<Case> {
    places(48, -20.0, 20.0, 2)
        .into_iter()
        .map(|place| match *place.as_slice() {
            [x, y] => (vec![x, y], noise(x, y)),
            _ => (place, Vec::new()),
        })
        .collect()
}

fn deep(noise: impl Fn(f32, f32, f32) -> Vec<f32>) -> Vec<Case> {
    places(64, -20.0, 20.0, 3)
        .into_iter()
        .map(|place| match *place.as_slice() {
            [x, y, z] => (vec![x, y, z], noise(x, y, z)),
            _ => (place, Vec::new()),
        })
        .collect()
}

#[test]
fn the_noise_is_what_it_was() {
    let now = BTreeMap::from([
        ("value_noise_2d", flat(|x, y| vec![value_noise_2d(x, y)])),
        ("perlin_2d", flat(|x, y| vec![perlin_2d(x, y)])),
        ("simplex_2d", flat(|x, y| vec![simplex_2d(x, y)])),
        ("worley_2d, seed 7", flat(|x, y| vec![worley_2d(x, y, 7)])),
        (
            "fbm_2d, 3, 2.1, 0.4",
            flat(|x, y| vec![fbm_2d(x, y, 3, 2.1, 0.4)]),
        ),
        (
            "domain_warp_2d, 2, 2.1, 0.4, 1.5",
            flat(|x, y| vec![domain_warp_2d(x, y, 2, 2.1, 0.4, 1.5)]),
        ),
        (
            "curl_2d, 0.1",
            flat(|x, y| {
                let (a, b) = curl_2d(x, y, 0.1);
                vec![a, b]
            }),
        ),
        (
            "value_noise_3d",
            deep(|x, y, z| vec![value_noise_3d(x, y, z)]),
        ),
        ("perlin_3d", deep(|x, y, z| vec![perlin_3d(x, y, z)])),
        ("simplex_3d", deep(|x, y, z| vec![simplex_3d(x, y, z)])),
        (
            "fbm_3d, 3, 2.1, 0.4",
            deep(|x, y, z| vec![fbm_3d(x, y, z, 3, 2.1, 0.4)]),
        ),
        (
            "domain_warp_3d, 2, 2.1, 0.4, 1.5",
            deep(|x, y, z| vec![domain_warp_3d(x, y, z, 2, 2.1, 0.4, 1.5)]),
        ),
        (
            "curl_3d, 0.1",
            deep(|x, y, z| {
                let (a, b, c) = curl_3d(x, y, z, 0.1);
                vec![a, b, c]
            }),
        ),
    ]);
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
