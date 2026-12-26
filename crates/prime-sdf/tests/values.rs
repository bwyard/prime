//! Every function at many places, next to what it was. The TypeScript package is tested with the same file.

use glam::{Vec2, Vec3, vec2, vec3};
use prime_sdf::*;
use reference_values::{Case, cases, check};
use std::collections::BTreeMap;
use std::path::Path;

fn with(shape: &[f32], cases: Vec<Case>) -> Vec<Case> {
    cases
        .into_iter()
        .map(|(place, result)| ([&place, shape].concat(), result))
        .collect()
}

/// Many places around one flat shape.
fn flat<const N: usize>(shape: [f32; N], distance: impl Fn(Vec2, [f32; N]) -> f32) -> Vec<Case> {
    let at = |[x, y]: [f32; 2]| vec![distance(vec2(x, y), shape)];
    with(&shape, cases(40, -6.0, 6.0, at))
}

/// Many places around one solid shape.
fn solid<const N: usize>(shape: [f32; N], distance: impl Fn(Vec3, [f32; N]) -> f32) -> Vec<Case> {
    let at = |[x, y, z]: [f32; 3]| vec![distance(vec3(x, y, z), shape)];
    with(&shape, cases(48, -5.0, 5.0, at))
}

fn moved<const N: usize>(by: [f32; N], place: impl Fn(Vec2, [f32; N]) -> Vec2) -> Vec<Case> {
    let at = |[x, y]: [f32; 2]| place(vec2(x, y), by).to_array().to_vec();
    with(&by, cases(24, -9.0, 9.0, at))
}

fn joined(join: impl Fn(f32, f32) -> f32) -> Vec<Case> {
    cases(24, -3.0, 3.0, |[a, b]| vec![join(a, b)])
}

fn blended(join: impl Fn(f32, f32, f32) -> f32) -> Vec<Case> {
    with(&[1.7], cases(32, -2.0, 2.0, |[a, b]| vec![join(a, b, 1.7)]))
}

fn shapes() -> Vec<(&'static str, Vec<Case>)> {
    vec![
        (
            "circle",
            flat([0.7, -1.2, 2.5], |p, [x, y, r]| circle(p, vec2(x, y), r)),
        ),
        (
            "box_2d",
            flat([0.7, -1.2, 3.1, 1.9], |p, [x, y, w, h]| {
                box_2d(p, vec2(x, y), vec2(w, h))
            }),
        ),
        (
            "rounded_box",
            flat([0.7, -1.2, 2.6, 1.4, 0.5], |p, [x, y, w, h, r]| {
                rounded_box(p, vec2(x, y), vec2(w, h), r)
            }),
        ),
        (
            "capsule_2d",
            flat([-2.3, 1.1, 3.4, -0.6, 0.8], |p, [ax, ay, bx, by, r]| {
                capsule_2d(p, vec2(ax, ay), vec2(bx, by), r)
            }),
        ),
        (
            "line_segment",
            flat([-2.3, 1.1, 3.4, -0.6, 0.2], |p, [ax, ay, bx, by, r]| {
                line_segment(p, vec2(ax, ay), vec2(bx, by), r)
            }),
        ),
        (
            "triangle",
            flat(
                [-3.2, -2.4, 4.1, -1.3, 0.6, 4.7],
                |p, [ax, ay, bx, by, cx, cy]| triangle(p, vec2(ax, ay), vec2(bx, by), vec2(cx, cy)),
            ),
        ),
        (
            "ring",
            flat([0.7, -1.2, 3.8, 2.1], |p, [x, y, outer, inner]| {
                ring(p, vec2(x, y), outer, inner)
            }),
        ),
        (
            "sphere",
            solid([0.7, -1.2, 0.4, 2.5], |p, [x, y, z, r]| {
                sphere(p, vec3(x, y, z), r)
            }),
        ),
        (
            "box_3d",
            solid([0.7, -1.2, 0.4, 3.1, 1.9, 2.4], |p, [x, y, z, w, h, d]| {
                box_3d(p, vec3(x, y, z), vec3(w, h, d))
            }),
        ),
        (
            "capsule_3d",
            solid(
                [-2.3, 1.1, -0.9, 3.4, -0.6, 1.8, 0.8],
                |p, [ax, ay, az, bx, by, bz, r]| {
                    capsule_3d(p, vec3(ax, ay, az), vec3(bx, by, bz), r)
                },
            ),
        ),
        (
            "cylinder",
            solid([0.7, -1.2, 0.4, 4.6, 2.2], |p, [x, y, z, height, r]| {
                cylinder(p, vec3(x, y, z), height, r)
            }),
        ),
        (
            "torus",
            solid([0.7, -1.2, 0.4, 3.0, 1.1], |p, [x, y, z, major, minor]| {
                torus(p, vec3(x, y, z), major, minor)
            }),
        ),
        (
            "plane",
            solid([0.48, 0.6, 0.64, 1.3], |p, [x, y, z, offset]| {
                plane(p, vec3(x, y, z), offset)
            }),
        ),
    ]
}

fn changes() -> Vec<(&'static str, Vec<Case>)> {
    vec![
        ("union", joined(union)),
        ("intersection", joined(intersection)),
        ("subtract", joined(subtract)),
        ("xor", joined(xor)),
        ("smooth_union", blended(smooth_union)),
        ("smooth_intersection", blended(smooth_intersection)),
        ("smooth_subtract", blended(smooth_subtract)),
        (
            "translate",
            moved([1.7, -0.6], |p, [x, y]| translate(p, vec2(x, y))),
        ),
        ("rotate_2d", moved([0.9], |p, [angle]| rotate_2d(p, angle))),
        ("scale", moved([2.5], |p, [factor]| scale(p, factor))),
        (
            "repeat",
            moved([3.1, 4.7], |p, [x, y]| repeat(p, vec2(x, y))),
        ),
        ("mirror_x", moved([], |p, []| mirror_x(p))),
        ("mirror_y", moved([], |p, []| mirror_y(p))),
        (
            "elongate",
            moved([2.2, 3.6], |p, [x, y]| elongate(p, vec2(x, y))),
        ),
    ]
}

#[test]
fn the_results_are_what_they_were() {
    let now = shapes()
        .into_iter()
        .chain(changes())
        .collect::<BTreeMap<_, _>>();
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
