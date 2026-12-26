//! Every function for many places, next to what it was. The TypeScript package is tested with the same file.

use prime_spatial::*;
use reference_values::{Case, cases, check};
use std::collections::BTreeMap;
use std::path::Path;

type Place = (f32, f32, f32);

const LOW: Place = (-1.5, -2.0, -1.0);
const HIGH: Place = (2.0, 1.0, 3.0);
/// A leaning room, whose walls all face inwards.
const ROOM: [(f32, f32, f32, f32); 6] = [
    (0.8, 0.6, 0.0, 3.0),
    (-0.6, 0.8, 0.0, 2.5),
    (0.0, -1.0, 0.0, 2.0),
    (0.0, 0.6, -0.8, 3.5),
    (-1.0, 0.0, 0.0, 4.0),
    (0.48, 0.0, 0.877_268_5, 2.25),
];

fn some(hit: Option<f32>) -> Vec<f32> {
    hit.into_iter().collect()
}

fn yes(is: bool) -> Vec<f32> {
    vec![f32::from(u8::from(is))]
}

fn list(place: Place) -> Vec<f32> {
    <[f32; 3]>::from(place).to_vec()
}

/// A ray from far away through a place near the middle.
fn rays(hit: impl Fn(Place, Place) -> Option<f32>) -> Vec<Case> {
    cases(40, -4.0, 4.0, |[x, y, z, a, b, c]| {
        some(hit((x, y, z), (a - x, b - y, c - z)))
    })
}

fn spots(function: impl Fn(Place) -> Vec<f32>) -> Vec<Case> {
    cases(40, -4.0, 4.0, |[x, y, z]| function((x, y, z)))
}

fn far((x, y, z): Place) -> Place {
    (x + 1.5, y + 0.5, z + 2.0)
}

#[test]
fn the_results_are_what_they_were() {
    let now = BTreeMap::from([
        ("ray_aabb", rays(|from, to| ray_aabb(from, to, LOW, HIGH))),
        (
            "ray_sphere",
            rays(|from, to| ray_sphere(from, to, (0.5, -0.5, 1.0), 2.0)),
        ),
        (
            "ray_plane",
            rays(|from, to| ray_plane(from, to, (0.48, 0.6, 0.64), 1.3)),
        ),
        (
            "aabb_overlaps",
            spots(|p| yes(aabb_overlaps(LOW, HIGH, p, far(p)))),
        ),
        ("aabb_contains", spots(|p| yes(aabb_contains(LOW, HIGH, p)))),
        (
            "aabb_union",
            spots(|p| {
                let (low, high) = aabb_union(LOW, HIGH, p, far(p));
                [list(low), list(high)].concat()
            }),
        ),
        (
            "aabb_closest_point",
            spots(|p| list(aabb_closest_point(LOW, HIGH, p))),
        ),
        (
            "frustum_cull_sphere",
            spots(|p| yes(frustum_cull_sphere(&ROOM, p, 0.5))),
        ),
        (
            "frustum_cull_aabb",
            spots(|p| yes(frustum_cull_aabb(p, far(p), &ROOM))),
        ),
    ]);
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
