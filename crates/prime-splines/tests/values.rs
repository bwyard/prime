//! Every function at many places, next to what it was. The TypeScript package is tested with the same file.

use prime_splines::*;
use reference_values::{Case, cases, check};
use std::collections::BTreeMap;
use std::path::Path;

type Place = (f32, f32, f32);
type Turn = (f32, f32, f32, f32);

const A: Place = (-2.0, 1.0, 0.5);
const B: Place = (0.5, 3.0, -1.5);
const C: Place = (3.0, -2.5, 2.0);
const D: Place = (4.5, 0.5, -0.5);

const TURN: Turn = (0.1, 0.5, -0.1, 0.854_400_4);
const FAR: Turn = (0.7, -0.1, 0.5, 0.5);
const OPPOSITE: Turn = (-0.5, -0.5, 0.5, -0.5);
const NEAR: Turn = (0.12, 0.49, -0.11, 0.856_387_8);

fn along(curve: impl Fn(f32) -> Vec<f32>) -> Vec<Case> {
    cases(24, -0.2, 1.2, |[t]| curve(t))
}

fn curve(place: impl Fn(f32) -> Place) -> Vec<Case> {
    along(|t| <[f32; 3]>::from(place(t)).to_vec())
}

fn turning(to: Turn) -> Vec<Case> {
    along(|t| <[f32; 4]>::from(slerp(t, TURN, to)).to_vec())
}

fn four(curve: impl Fn(f32, f32, f32, f32, f32) -> f32) -> Vec<Case> {
    cases(24, -2.0, 2.0, |[t, a, b, c, d]| vec![curve(t, a, b, c, d)])
}

#[test]
fn the_results_are_what_they_were() {
    let now = BTreeMap::from([
        (
            "bezier_quadratic",
            cases(24, -2.0, 2.0, |[t, a, b, c]| {
                vec![bezier_quadratic(t, a, b, c)]
            }),
        ),
        ("bezier_cubic", four(bezier_cubic)),
        ("hermite", four(hermite)),
        ("catmull_rom", four(catmull_rom)),
        ("b_spline_cubic", four(b_spline_cubic)),
        (
            "bezier_quadratic_3d",
            curve(|t| bezier_quadratic_3d(t, A, B, C)),
        ),
        ("bezier_cubic_3d", curve(|t| bezier_cubic_3d(t, A, B, C, D))),
        ("hermite_3d", curve(|t| hermite_3d(t, A, B, C, D))),
        ("catmull_rom_3d", curve(|t| catmull_rom_3d(t, A, B, C, D))),
        (
            "b_spline_cubic_3d",
            curve(|t| b_spline_cubic_3d(t, A, B, C, D)),
        ),
        ("slerp, far", turning(FAR)),
        ("slerp, opposite", turning(OPPOSITE)),
        ("slerp, near", turning(NEAR)),
        (
            "bezier_cubic_arc_length, 20",
            cases(16, -3.0, 3.0, |[a, b, c, d]| {
                vec![bezier_cubic_arc_length(a, b, c, d, 20)]
            }),
        ),
        (
            "bezier_cubic_arc_length_3d, 20",
            cases(16, -3.0, 3.0, |[x, y, z]| {
                vec![bezier_cubic_arc_length_3d(A, B, (x, y, z), D, 20)]
            }),
        ),
        (
            "bezier_cubic_t_at_length, 20, 18",
            cases(16, 0.0, 9.0, |[length]| {
                vec![bezier_cubic_t_at_length(
                    -2.0, 5.0, -3.0, 4.0, length, 20, 18,
                )]
            }),
        ),
        (
            "bezier_cubic_t_at_length_3d, 20, 18",
            cases(16, 0.0, 12.0, |[length]| {
                vec![bezier_cubic_t_at_length_3d(A, B, C, D, length, 20, 18)]
            }),
        ),
    ]);
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
