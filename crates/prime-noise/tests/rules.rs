//! What holds for noise at every place.

use prime_noise::{
    curl_2d, curl_3d, perlin_2d, perlin_3d, simplex_2d, simplex_3d, value_noise_2d, value_noise_3d,
    worley_2d,
};
use proptest::prelude::*;
use random_numbers::numbers;

const STEP: f32 = 1e-3;

/// Noise has no edges: over a step of a thousandth it changes by at most `steepest` thousandths, and rounding.
fn is_smooth(here: f32, near: f32, steepest: f32) -> bool {
    (here - near).abs() <= steepest * STEP + 1e-4
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    #[test]
    fn flat_noise_has_no_edges_and_stays_in_its_range(x in numbers(-50.0_f32..50.0), y in numbers(-50.0_f32..50.0), turn in numbers(0.0_f32..6.3)) {
        let (a, b) = (x + STEP * turn.cos(), y + STEP * turn.sin());
        prop_assert!(is_smooth(value_noise_2d(x, y), value_noise_2d(a, b), 3.0));
        prop_assert!(is_smooth(perlin_2d(x, y), perlin_2d(a, b), 4.0));
        prop_assert!(is_smooth(simplex_2d(x, y), simplex_2d(a, b), 12.0));
        prop_assert!((0.0..=1.0).contains(&value_noise_2d(x, y)));
        prop_assert!(perlin_2d(x, y).abs() <= 1.0);
        prop_assert!(simplex_2d(x, y).abs() <= 1.0);
    }

    #[test]
    fn deep_noise_has_no_edges_and_stays_in_its_range(
        x in numbers(-50.0_f32..50.0), y in numbers(-50.0_f32..50.0), z in numbers(-50.0_f32..50.0), turn in numbers(0.0_f32..6.3), tilt in numbers(-1.5_f32..1.5),
    ) {
        let (a, b, c) = (x + STEP * turn.cos() * tilt.cos(), y + STEP * turn.sin() * tilt.cos(), z + STEP * tilt.sin());
        prop_assert!(is_smooth(value_noise_3d(x, y, z), value_noise_3d(a, b, c), 4.0));
        prop_assert!(is_smooth(perlin_3d(x, y, z), perlin_3d(a, b, c), 6.0));
        prop_assert!(is_smooth(simplex_3d(x, y, z), simplex_3d(a, b, c), 12.0));
        prop_assert!((0.0..=1.0).contains(&value_noise_3d(x, y, z)));
        prop_assert!(perlin_3d(x, y, z).abs() <= 1.5);
        prop_assert!(simplex_3d(x, y, z).abs() <= 1.1);
    }

    /// The distance to the nearest point cannot change faster than one moves.
    #[test]
    fn worley_noise_is_a_distance(x in numbers(-50.0_f32..50.0), y in numbers(-50.0_f32..50.0), a in numbers(-0.5_f32..0.5), b in numbers(-0.5_f32..0.5), seed: u32) {
        let change = (worley_2d(x, y, seed) - worley_2d(x + a, y + b, seed)).abs();
        prop_assert!(change <= a.hypot(b) + 1e-4, "{change}");
    }

    /// What flows into a small square or cube flows out again.
    #[test]
    fn curl_noise_has_no_sources(x in numbers(-20.0_f32..20.0), y in numbers(-20.0_f32..20.0), z in numbers(-20.0_f32..20.0)) {
        // With the same step inside and out, the differences cancel exactly but for rounding.
        const H: f32 = 0.125;
        let flat = (curl_2d(x + H, y, H).0 - curl_2d(x - H, y, H).0) + (curl_2d(x, y + H, H).1 - curl_2d(x, y - H, H).1);
        prop_assert!(flat.abs() < 1e-3, "{flat}");
        let deep = (curl_3d(x + H, y, z, H).0 - curl_3d(x - H, y, z, H).0)
            + (curl_3d(x, y + H, z, H).1 - curl_3d(x, y - H, z, H).1)
            + (curl_3d(x, y, z + H, H).2 - curl_3d(x, y, z - H, H).2);
        prop_assert!(deep.abs() < 1e-3, "{deep}");
    }
}
