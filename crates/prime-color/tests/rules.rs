//! What holds for every colour.

#![expect(clippy::float_cmp, reason = "the values are exact")]

use prime_color::*;
use proptest::prelude::*;
use random_numbers::numbers;

type Color = (f32, f32, f32);

fn color() -> impl Strategy<Value = Color> {
    let part = || numbers(0.0_f32..=1.0);
    (part(), part(), part())
}

fn near(a: Color, b: Color, by: f32) -> bool {
    (a.0 - b.0).abs() <= by && (a.1 - b.1).abs() <= by && (a.2 - b.2).abs() <= by
}

fn lightness((r, g, b): Color) -> f32 {
    srgb_to_hsl(r, g, b).2
}

#[test]
fn black_and_white_are_the_furthest_apart() {
    assert!((contrast_ratio(1.0, 1.0, 1.0, 0.0, 0.0, 0.0) - 21.0).abs() < 1e-3);
    assert!((luminance(1.0, 1.0, 1.0) - 1.0).abs() < 1e-6);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    #[test]
    fn a_colour_comes_back_from_every_space(c in color()) {
        let (r, g, b) = c;
        let (x, y, z) = srgb_to_linear(r, g, b);
        prop_assert!(near(linear_to_srgb(x, y, z), c, 1e-4));
        let (x, y, z) = srgb_to_oklab(r, g, b);
        prop_assert!(near(oklab_to_srgb(x, y, z), c, 2e-3));
        let (x, y, z) = srgb_to_hsl(r, g, b);
        prop_assert!(near(hsl_to_srgb(x, y, z), c, 1e-3));
        let (x, y, z) = srgb_to_hsv(r, g, b);
        prop_assert!(near(hsv_to_srgb(x, y, z), c, 1e-3));
    }

    #[test]
    fn a_hue_is_the_same_in_both_wheels(c in color()) {
        let (h, _, l) = srgb_to_hsl(c.0, c.1, c.2);
        let (other, _, v) = srgb_to_hsv(c.0, c.1, c.2);
        prop_assert!((0.0..=360.0).contains(&h) && (0.0..=360.0).contains(&other));
        let apart = (h - other).abs();
        prop_assert!(apart.min(360.0 - apart) < 0.1, "{h} {other}");
        prop_assert!(v >= l);
    }

    #[test]
    fn a_grey_has_no_colour(v in numbers(0.0_f32..=1.0)) {
        prop_assert_eq!(srgb_to_hsl(v, v, v), (0.0, 0.0, v));
        prop_assert_eq!(srgb_to_hsv(v, v, v), (0.0, 0.0, v));
        let (_, a, b) = srgb_to_oklab(v, v, v);
        prop_assert!(a.abs() < 1e-3 && b.abs() < 1e-3);
    }

    #[test]
    fn a_mix_goes_from_one_colour_to_the_other(c in color(), d in color(), t in numbers(0.0_f32..=1.0)) {
        let mix = |a: Color, b: Color, t| oklab_mix(a.0, a.1, a.2, b.0, b.1, b.2, t);
        prop_assert!(near(mix(c, d, 0.0), c, 2e-3) && near(mix(c, d, 1.0), d, 2e-3));
        prop_assert!(near(mix(c, d, t), mix(d, c, 1.0 - t), 2e-3));
        prop_assert!(near(mix(c, c, t), c, 2e-3));
    }

    #[test]
    fn contrast_is_the_same_both_ways(c in color(), d in color()) {
        let ratio = contrast_ratio(c.0, c.1, c.2, d.0, d.1, d.2);
        prop_assert_eq!(ratio, contrast_ratio(d.0, d.1, d.2, c.0, c.1, c.2));
        prop_assert!((1.0..=21.001).contains(&ratio), "{ratio}");
    }

    #[test]
    fn a_palette_turns_the_hue_and_nothing_else(c in color()) {
        let (h, s, _) = srgb_to_hsl(c.0, c.1, c.2);
        prop_assume!(s > 0.1 && (0.1..0.9).contains(&lightness(c)));
        let (left, right) = palette_triadic(c.0, c.1, c.2);
        let (after, before) = palette_analogous(c.0, c.1, c.2);
        for (other, by) in [(palette_complementary(c.0, c.1, c.2), 180.0), (left, 120.0), (right, 240.0), (after, 30.0), (before, 330.0)] {
            let (turned, strength, light) = srgb_to_hsl(other.0, other.1, other.2);
            let apart = (turned - h - by).rem_euclid(360.0);
            prop_assert!(apart.min(360.0 - apart) < 0.1, "{by}: {turned} from {h}");
            prop_assert!((strength - s).abs() < 2e-3 && (light - lightness(c)).abs() < 2e-3);
        }
    }
}
