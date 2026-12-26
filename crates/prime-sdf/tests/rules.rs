//! What holds for shapes at every place.

use glam::{Vec2, Vec3, vec2, vec3};
use prime_sdf::*;
use proptest::prelude::*;
use random_numbers::numbers;

fn place() -> impl Strategy<Value = Vec2> {
    (numbers(-9.0_f32..9.0), numbers(-9.0_f32..9.0)).prop_map(|(x, y)| vec2(x, y))
}

fn deep_place() -> impl Strategy<Value = Vec3> {
    (
        numbers(-9.0_f32..9.0),
        numbers(-9.0_f32..9.0),
        numbers(-9.0_f32..9.0),
    )
        .prop_map(|(x, y, z)| vec3(x, y, z))
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-3
}

const A: Vec2 = vec2(-3.2, -2.4);
const B: Vec2 = vec2(4.1, -1.3);
const C: Vec2 = vec2(0.6, 4.7);

fn flat_shapes(p: Vec2) -> [f32; 8] {
    [
        circle(p, A, 2.5),
        box_2d(p, B, vec2(3.1, 1.9)),
        rounded_box(p, C, vec2(2.6, 1.4), 0.5),
        capsule_2d(p, A, B, 0.8),
        line_segment(p, B, C, 0.2),
        triangle(p, A, B, C),
        triangle(p, C, B, A),
        ring(p, A, 3.8, 2.1),
    ]
}

fn solid_shapes(p: Vec3) -> [f32; 6] {
    let (a, b) = (A.extend(1.1), B.extend(-2.0));
    [
        sphere(p, a, 2.5),
        box_3d(p, b, vec3(3.1, 1.9, 2.4)),
        capsule_3d(p, a, b, 0.8),
        cylinder(p, a, 4.6, 2.2),
        torus(p, b, 3.0, 1.1),
        plane(p, vec3(0.48, 0.6, 0.64), 1.3),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    /// What makes it safe to walk towards a shape by the distance to it.
    #[test]
    fn a_distance_changes_no_faster_than_one_moves(p in place(), q in place(), u in deep_place(), v in deep_place()) {
        for (n, (here, there)) in flat_shapes(p).into_iter().zip(flat_shapes(q)).enumerate() {
            prop_assert!((here - there).abs() <= p.distance(q) + 1e-3, "flat shape {n}");
        }
        for (n, (here, there)) in solid_shapes(u).into_iter().zip(solid_shapes(v)).enumerate() {
            prop_assert!((here - there).abs() <= u.distance(v) + 1e-3, "solid shape {n}");
        }
    }

    #[test]
    fn a_triangle_is_the_same_from_every_corner(p in place(), a in place(), b in place(), c in place()) {
        prop_assume!((b - a).perp_dot(c - a).abs() > 1.0);
        let distance = triangle(p, a, b, c);
        for other in [triangle(p, b, c, a), triangle(p, c, a, b), triangle(p, c, b, a)] {
            prop_assert!(close(distance, other));
        }
        prop_assert!(triangle((a + b + c) / 3.0, a, b, c) < 0.0);
        prop_assert!(triangle(a + (a - (b + c) / 2.0) * 0.5, a, b, c) > 0.0);
    }

    #[test]
    fn a_solid_shape_cut_through_the_middle_is_the_flat_one(p in place(), radius in numbers(0.1_f32..5.0)) {
        let (deep, a, b) = (p.extend(0.0), A.extend(0.0), B.extend(0.0));
        prop_assert!(close(sphere(deep, a, radius), circle(p, A, radius)));
        prop_assert!(close(capsule_3d(deep, a, b, radius), capsule_2d(p, A, B, radius)));
        let size = vec2(radius, 2.0);
        prop_assert!(close(box_3d(deep, a, size.extend(50.0)), box_2d(p, A, size)));
        let standing = vec2(radius, 2.5);
        prop_assert!(close(cylinder(deep, a, 5.0, radius), box_2d(p, A, standing)));
    }

    /// Inside a joined shape is inside the right ones of the two.
    #[test]
    fn joined_shapes_have_the_right_inside(a in numbers(-3.0_f32..3.0), b in numbers(-3.0_f32..3.0)) {
        let (in_a, in_b) = (a < 0.0, b < 0.0);
        prop_assume!(a != 0.0 && b != 0.0);
        prop_assert_eq!(union(a, b) < 0.0, in_a || in_b);
        prop_assert_eq!(intersection(a, b) < 0.0, in_a && in_b);
        prop_assert_eq!(subtract(a, b) < 0.0, in_a && !in_b);
        prop_assert_eq!(xor(a, b) < 0.0, in_a != in_b);
    }

    /// A soft edge adds at most a quarter of its width, and nothing further away.
    #[test]
    fn a_soft_edge_is_only_near_the_edge(a in numbers(-3.0_f32..3.0), b in numbers(-3.0_f32..3.0), width in numbers(0.1_f32..3.0)) {
        let pairs = [
            (union(a, b) - smooth_union(a, b, width), (a - b).abs()),
            (smooth_intersection(a, b, width) - intersection(a, b), (a - b).abs()),
            (smooth_subtract(a, b, width) - subtract(a, b), (a + b).abs()),
        ];
        for (added, apart) in pairs {
            prop_assert!((-1e-5..=width / 4.0 + 1e-5).contains(&added), "{added}");
            prop_assert!(apart < width || added.abs() < 1e-5, "{added} at {apart}");
        }
    }

    #[test]
    fn moving_the_space_moves_the_shape(p in place(), by in place(), angle in numbers(-7.0_f32..7.0), factor in numbers(0.25_f32..5.0)) {
        prop_assert!(close(circle(translate(p, by), A, 2.5), circle(p, A + by, 2.5)));
        prop_assert!(close(rotate_2d(p, angle).length(), p.length()));
        prop_assert!(rotate_2d(rotate_2d(p, angle), -angle).distance(p) < 1e-3);
        let grown = circle(scale(p, factor), Vec2::ZERO, 1.0) * factor;
        prop_assert!((grown - circle(p, Vec2::ZERO, factor)).abs() < 1e-2);
    }

    #[test]
    fn a_repeated_space_is_the_same_in_every_tile(p in place(), x in numbers(0.5_f32..5.0), y in numbers(0.5_f32..5.0)) {
        let tile = vec2(x, y);
        let here = repeat(p, tile);
        prop_assert!(here.abs().cmple(tile / 2.0 + 1e-3).all());
        // A place on the edge of a tile may land on either side.
        let apart = (repeat(p + tile, tile) - here).abs();
        prop_assert!(apart.min((tile - apart).abs()).max_element() < 1e-2);
    }

    #[test]
    fn a_mirror_shows_the_same_on_both_sides(p in place(), size in place()) {
        prop_assert_eq!(mirror_x(p), mirror_x(vec2(-p.x, p.y)));
        prop_assert_eq!(mirror_y(p), mirror_y(vec2(p.x, -p.y)));
        // A stretched circle is a capsule.
        let half = vec2(size.x.abs(), 0.0);
        prop_assume!(half.x > 0.1);
        prop_assert!(close(circle(elongate(p, half), Vec2::ZERO, 1.0), capsule_2d(p, -half, half, 1.0)));
    }
}
