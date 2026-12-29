//! Every function at many places, next to what it was. The TypeScript package is tested with the same file.

use prime_interp::*;
use reference_values::{Case, cases, check};
use std::collections::BTreeMap;
use std::path::Path;

fn easing(ease: impl Fn(f32) -> f32) -> Vec<Case> {
    cases(32, 0.0, 1.0, |[t]| vec![ease(t)])
}

#[test]
fn the_results_are_what_they_were() {
    let now = BTreeMap::from([
        (
            "lerp",
            cases(16, -3.0, 3.0, |[a, b, t]| vec![lerp(a, b, t)]),
        ),
        (
            "lerp_clamped",
            cases(32, -2.0, 2.0, |[a, b, t]| vec![lerp_clamped(a, b, t)]),
        ),
        (
            "inv_lerp",
            cases(16, -3.0, 3.0, |[a, b, v]| vec![inv_lerp(a, b, v)]),
        ),
        (
            "remap",
            cases(16, -3.0, 3.0, |[v, a, b, c, d]| vec![remap(v, a, b, c, d)]),
        ),
        (
            "step_toward",
            cases(32, -1.0, 3.0, |[value, target, step]| {
                vec![step_toward(value, target, step)]
            }),
        ),
        (
            "repeat",
            cases(32, -9.0, 9.0, |[t, length]| vec![repeat(t, length)]),
        ),
        (
            "pingpong",
            cases(32, -9.0, 9.0, |[t, length]| vec![pingpong(t, length)]),
        ),
        (
            "smoothstep",
            cases(48, -3.0, 3.0, |[a, b, x]| vec![smoothstep(a, b, x)]),
        ),
        (
            "smootherstep",
            cases(48, -3.0, 3.0, |[a, b, x]| vec![smootherstep(a, b, x)]),
        ),
        ("ease_in_quad", easing(ease_in_quad)),
        ("ease_out_quad", easing(ease_out_quad)),
        ("ease_in_out_quad", easing(ease_in_out_quad)),
        ("ease_in_cubic", easing(ease_in_cubic)),
        ("ease_out_cubic", easing(ease_out_cubic)),
        ("ease_in_out_cubic", easing(ease_in_out_cubic)),
        ("ease_in_quart", easing(ease_in_quart)),
        ("ease_out_quart", easing(ease_out_quart)),
        ("ease_in_out_quart", easing(ease_in_out_quart)),
        ("ease_in_quint", easing(ease_in_quint)),
        ("ease_out_quint", easing(ease_out_quint)),
        ("ease_in_out_quint", easing(ease_in_out_quint)),
        ("ease_in_sine", easing(ease_in_sine)),
        ("ease_out_sine", easing(ease_out_sine)),
        ("ease_in_out_sine", easing(ease_in_out_sine)),
        ("ease_in_expo", easing(ease_in_expo)),
        ("ease_out_expo", easing(ease_out_expo)),
        ("ease_in_out_expo", easing(ease_in_out_expo)),
        ("ease_in_circ", easing(ease_in_circ)),
        ("ease_out_circ", easing(ease_out_circ)),
        ("ease_in_out_circ", easing(ease_in_out_circ)),
        ("ease_in_elastic", easing(ease_in_elastic)),
        ("ease_out_elastic", easing(ease_out_elastic)),
        ("ease_in_out_elastic", easing(ease_in_out_elastic)),
        ("ease_in_bounce", easing(ease_in_bounce)),
        ("ease_out_bounce", easing(ease_out_bounce)),
        ("ease_in_out_bounce", easing(ease_in_out_bounce)),
        ("ease_in_back", easing(ease_in_back)),
        ("ease_out_back", easing(ease_out_back)),
    ]);
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
