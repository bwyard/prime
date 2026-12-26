//! What holds for all points.

use prime_voronoi::*;
use proptest::prelude::*;
use random_numbers::numbers;

type Point = (f32, f32);

fn far(a: Point, b: Point) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn place() -> impl Strategy<Value = Point> {
    (numbers(-9.0_f32..9.0), numbers(-9.0_f32..9.0))
}

fn places() -> impl Strategy<Value = Vec<Point>> {
    prop::collection::vec(place(), 2..12)
}

/// One point near every crossing of a grid, so that no two are close.
fn scattered() -> impl Strategy<Value = Vec<Point>> {
    prop::collection::vec((numbers(-0.25_f32..0.25), numbers(-0.25_f32..0.25)), 16).prop_map(
        |moves| {
            moves
                .into_iter()
                .zip(0_u8..)
                .map(|((x, y), n)| (f32::from(n % 4) + x, f32::from(n / 4) + y))
                .collect()
        },
    )
}

/// The middle and the radius of the circle through three points.
fn circle(a: Point, b: Point, c: Point) -> (Point, f32) {
    let (bx, by, cx, cy) = (b.0 - a.0, b.1 - a.1, c.0 - a.0, c.1 - a.1);
    let twice = 2.0 * (bx * cy - by * cx);
    let (bb, cc) = (bx * bx + by * by, cx * cx + cy * cy);
    let middle = (
        a.0 + (cy * bb - by * cc) / twice,
        a.1 + (bx * cc - cx * bb) / twice,
    );
    (middle, far(middle, a))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    #[test]
    fn the_nearest_is_nearer_than_all_others(p in place(), seeds in places()) {
        let mut all: Vec<f32> = seeds.iter().map(|seed| far(p, *seed)).collect();
        let (nearest, distance) = voronoi_nearest_2d(p, &seeds).unwrap_or((99, 0.0));
        prop_assert!((all.get(nearest).copied().unwrap_or(f32::MAX) - distance).abs() < 1e-4);
        all.sort_by(f32::total_cmp);
        let (one, two) = voronoi_f1_f2_2d(p, &seeds).unwrap_or_default();
        prop_assert!(all.starts_with(&[]) && (all[0] - one).abs() < 1e-4 && (all[1] - two).abs() < 1e-4);
        prop_assert!((distance - one).abs() < 1e-4);
    }

    /// Every seed goes to the middle of the samples nearest to it, so the samples are as near or nearer.
    #[test]
    fn relaxing_brings_the_seeds_nearer(seeds in places(), samples in prop::collection::vec(place(), 1..40)) {
        let spread = |seeds: &[Point]| samples.iter().filter_map(|p| voronoi_nearest_2d(*p, seeds)).map(|(_, far)| far * far).sum::<f32>();
        let next = lloyd_relax_step_2d(&seeds, &samples);
        prop_assert_eq!(next.len(), seeds.len());
        prop_assert!(spread(&next) <= spread(&seeds) * 1.000_1 + 1e-3);
    }

    #[test]
    fn no_point_is_inside_the_circle_of_a_triangle(points in scattered()) {
        let triangles = delaunay_2d(&points);
        prop_assert!(triangles.len() >= 18, "{}", triangles.len());
        for (a, b, c) in triangles {
            let (middle, radius) = circle(points[a], points[b], points[c]);
            prop_assume!(radius < 20.0);
            prop_assert!(points.iter().all(|p| far(*p, middle) > radius - 1e-2));
        }
    }
}
