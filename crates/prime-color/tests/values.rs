//! Every function for many colours, next to what it was. The TypeScript package is tested with the same file.

use prime_color::*;
use reference_values::{Case, cases, check};
use std::collections::BTreeMap;
use std::path::Path;

type Color = (f32, f32, f32);

fn list(color: Color) -> Vec<f32> {
    <[f32; 3]>::from(color).to_vec()
}

fn lists((one, other): (Color, Color)) -> Vec<f32> {
    [list(one), list(other)].concat()
}

fn colors(change: impl Fn(f32, f32, f32) -> Vec<f32>) -> Vec<Case> {
    cases(40, 0.0, 1.0, |[r, g, b]| change(r, g, b))
}

#[test]
fn the_results_are_what_they_were() {
    let now = BTreeMap::from([
        (
            "srgb_to_linear",
            colors(|r, g, b| list(srgb_to_linear(r, g, b))),
        ),
        (
            "linear_to_srgb",
            colors(|r, g, b| list(linear_to_srgb(r, g, b))),
        ),
        // Colours near black take another path.
        (
            "srgb_to_linear, a tenth",
            colors(|r, g, b| list(srgb_to_linear(r / 10.0, g / 10.0, b / 10.0))),
        ),
        (
            "linear_to_srgb, a hundredth",
            colors(|r, g, b| list(linear_to_srgb(r / 100.0, g / 100.0, b / 100.0))),
        ),
        (
            "srgb_to_oklab",
            colors(|r, g, b| list(srgb_to_oklab(r, g, b))),
        ),
        (
            "oklab_to_srgb, a and b less a half",
            colors(|l, a, b| list(oklab_to_srgb(l, a - 0.5, b - 0.5))),
        ),
        ("srgb_to_hsl", colors(|r, g, b| list(srgb_to_hsl(r, g, b)))),
        ("srgb_to_hsv", colors(|r, g, b| list(srgb_to_hsv(r, g, b)))),
        (
            "hsl_to_srgb, turns",
            colors(|h, s, l| list(hsl_to_srgb(h * 360.0, s, l))),
        ),
        (
            "hsv_to_srgb, turns",
            colors(|h, s, v| list(hsv_to_srgb(h * 360.0, s, v))),
        ),
        (
            "oklab_mix, with 0.2 0.7 0.4",
            cases(24, 0.0, 1.0, |[r, g, b, t]| {
                list(oklab_mix(r, g, b, 0.2, 0.7, 0.4, t))
            }),
        ),
        ("luminance", colors(|r, g, b| vec![luminance(r, g, b)])),
        (
            "contrast_ratio",
            cases(24, 0.0, 1.0, |[a, b, c, d, e, f]| {
                vec![contrast_ratio(a, b, c, d, e, f)]
            }),
        ),
        (
            "palette_complementary",
            colors(|r, g, b| list(palette_complementary(r, g, b))),
        ),
        (
            "palette_triadic",
            colors(|r, g, b| lists(palette_triadic(r, g, b))),
        ),
        (
            "palette_analogous",
            colors(|r, g, b| lists(palette_analogous(r, g, b))),
        ),
    ]);
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
