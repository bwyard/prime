//! What holds for every ray and every box.

use prime_spatial::*;
use proptest::prelude::*;
use random_numbers::numbers;

type Place = (f32, f32, f32);

fn place() -> impl Strategy<Value = Place> {
    let side = || numbers(-5.0_f32..5.0);
    (side(), side(), side())
}

fn boxed() -> impl Strategy<Value = (Place, Place)> {
    let size = || numbers(0.5_f32..4.0);
    (place(), (size(), size(), size())).prop_map(|(low, size)| (low, along(low, size, 1.0)))
}

fn along(from: Place, way: Place, t: f32) -> Place {
    (from.0 + t * way.0, from.1 + t * way.1, from.2 + t * way.2)
}

fn dot(a: Place, b: Place) -> f32 {
    a.0 * b.0 + a.1 * b.1 + a.2 * b.2
}

fn minus(a: Place, b: Place) -> Place {
    along(a, b, -1.0)
}

fn far(a: Place, b: Place) -> f32 {
    dot(minus(a, b), minus(a, b)).sqrt()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    #[test]
    fn a_ray_meets_the_surface_where_it_says(from in place(), way in place(), center in place(), radius in numbers(0.5_f32..4.0)) {
        prop_assume!(dot(way, way) > 1.0);
        if let Some(t) = ray_sphere(from, way, center, radius) {
            prop_assert!(t > 0.0 && (far(along(from, way, t), center) - radius).abs() < 1e-2);
        }
        // One that goes to the middle always meets it, and so does one that starts inside.
        prop_assert!(ray_sphere(from, minus(center, from), center, radius).is_some() || far(from, center) < 1e-2);
        prop_assert!(ray_sphere(center, way, center, radius).is_some());
    }

    #[test]
    fn a_ray_meets_a_plane_where_it_says(from in place(), way in place(), distance in numbers(-4.0_f32..4.0)) {
        let normal = (0.48, 0.6, 0.64);
        let towards = dot(normal, way);
        prop_assume!(towards.abs() > 0.1);
        let ahead = (distance - dot(normal, from)) / towards;
        prop_assume!(ahead.abs() > 1e-3);
        let hit = ray_plane(from, way, normal, distance);
        prop_assert_eq!(hit.is_some(), ahead > 0.0);
        prop_assert!(hit.is_none_or(|t| (dot(normal, along(from, way, t)) - distance).abs() < 1e-2));
    }

    #[test]
    fn a_ray_meets_a_box_on_its_side(from in place(), way in place(), (low, high) in boxed(), part in place()) {
        prop_assume!(way.0.abs().min(way.1.abs()).min(way.2.abs()) > 0.1);
        if let Some(t) = ray_aabb(from, way, low, high) {
            let hit = along(from, way, t);
            prop_assert!(t >= 0.0 && far(hit, aabb_closest_point(low, high, hit)) < 1e-2);
            let sides = [hit.0 - low.0, high.0 - hit.0, hit.1 - low.1, high.1 - hit.1, hit.2 - low.2, high.2 - hit.2];
            prop_assert!(sides.iter().any(|side| side.abs() < 1e-2));
        }
        // One towards a place inside always meets it.
        let share = |n: f32| (n + 5.0) / 10.0;
        let size = minus(high, low);
        let inside = (low.0 + share(part.0) * size.0, low.1 + share(part.1) * size.1, low.2 + share(part.2) * size.2);
        prop_assume!(far(from, inside) > 0.1);
        prop_assert!(ray_aabb(from, minus(inside, from), low, high).is_some());
    }

    #[test]
    fn boxes_agree_with_each_other((low, high) in boxed(), (a, b) in boxed(), p in place()) {
        let near = aabb_closest_point(low, high, p);
        prop_assert!(aabb_contains(low, high, near));
        prop_assert_eq!(aabb_contains(low, high, p), near == p);
        let overlap = aabb_overlaps(low, high, a, b);
        prop_assert_eq!(overlap, aabb_overlaps(a, b, low, high));
        // They share a place when the one nearest to the other's middle is in both.
        let shared = |n: usize, x: [f32; 3], y: [f32; 3]| x.get(n) <= y.get(n);
        let all = (0..3).all(|n| shared(n, low.into(), b.into()) && shared(n, a.into(), high.into()));
        prop_assert_eq!(overlap, all);
        let (from, to) = aabb_union(low, high, a, b);
        prop_assert!([low, high, a, b].into_iter().all(|corner| aabb_contains(from, to, corner)));
    }

    /// A room from -3 to 3, with walls that face inwards.
    #[test]
    fn what_is_out_of_the_room_is_not_seen((low, high) in boxed(), p in place(), radius in numbers(0.0_f32..2.0)) {
        let room = [(1.0, 0.0, 0.0, 3.0), (-1.0, 0.0, 0.0, 3.0), (0.0, 1.0, 0.0, 3.0), (0.0, -1.0, 0.0, 3.0), (0.0, 0.0, 1.0, 3.0), (0.0, 0.0, -1.0, 3.0)];
        let reach = p.0.abs().max(p.1.abs()).max(p.2.abs()) - 3.0;
        prop_assume!((reach - radius).abs() > 1e-4);
        prop_assert_eq!(frustum_cull_sphere(&room, p, radius), reach > radius);
        prop_assert_eq!(frustum_cull_aabb(low, high, &room), aabb_overlaps(low, high, (-3.0, -3.0, -3.0), (3.0, 3.0, 3.0)));
    }
}
