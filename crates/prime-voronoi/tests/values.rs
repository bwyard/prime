//! Every function for many places, next to what it was. The TypeScript package is tested with the same file.

use prime_voronoi::*;
use reference_values::{Case, cases, check};
use std::collections::BTreeMap;
use std::path::Path;

const SEEDS: [(f32, f32); 6] = [
    (-3.0, -2.0),
    (2.5, -3.5),
    (0.5, 0.25),
    (-2.0, 3.0),
    (3.5, 2.0),
    (0.0, -4.5),
];

fn around(function: impl Fn((f32, f32)) -> Vec<f32>) -> Vec<Case> {
    cases(32, -5.0, 5.0, |[x, y]| function((x, y)))
}

#[test]
fn the_results_are_what_they_were() {
    let now = BTreeMap::from([
        (
            "voronoi_nearest_2d",
            around(|p| {
                voronoi_nearest_2d(p, &SEEDS).map_or(vec![], |(n, far)| vec![n as f32, far])
            }),
        ),
        (
            "voronoi_f1_f2_2d",
            around(|p| voronoi_f1_f2_2d(p, &SEEDS).map_or(vec![], |(one, two)| vec![one, two])),
        ),
        (
            "lloyd_relax_step_2d",
            cases(12, -5.0, 5.0, |[a, b, c, d, e, f]| {
                let samples = [(a, b), (c, d), (e, f), (b, e), (f, c)];
                lloyd_relax_step_2d(&SEEDS, &samples)
                    .into_iter()
                    .flat_map(<[f32; 2]>::from)
                    .collect()
            }),
        ),
        (
            "delaunay_2d",
            cases(12, -5.0, 5.0, |[a, b, c, d, e, f]| {
                let points = [SEEDS.as_slice(), &[(a, b), (c, d), (e, f)]].concat();
                delaunay_2d(&points)
                    .into_iter()
                    .flat_map(|(a, b, c)| [a as f32, b as f32, c as f32])
                    .collect()
            }),
        ),
    ]);
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
