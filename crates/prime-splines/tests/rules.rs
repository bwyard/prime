//! What holds for every curve.

use prime_splines::*;
use proptest::prelude::*;
use random_numbers::numbers;

type Turn = (f32, f32, f32, f32);

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 2e-3
}

fn point() -> impl Strategy<Value = f32> {
    numbers(-5.0_f32..5.0)
}

fn share() -> impl Strategy<Value = f32> {
    numbers(0.0_f32..=1.0)
}

fn dot(a: Turn, b: Turn) -> f32 {
    a.0 * b.0 + a.1 * b.1 + a.2 * b.2 + a.3 * b.3
}

fn turn() -> impl Strategy<Value = Turn> {
    let side = || numbers(-1.0_f32..1.0);
    (side(), side(), side(), side())
        .prop_filter("a direction", |q| dot(*q, *q) > 0.1)
        .prop_map(|q| {
            let size = dot(q, q).sqrt();
            (q.0 / size, q.1 / size, q.2 / size, q.3 / size)
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    #[test]
    fn a_curve_goes_from_its_first_point_to_its_last(a in point(), b in point(), c in point(), d in point()) {
        prop_assert!(close(bezier_quadratic(0.0, a, b, c), a) && close(bezier_quadratic(1.0, a, b, c), c));
        prop_assert!(close(bezier_cubic(0.0, a, b, c, d), a) && close(bezier_cubic(1.0, a, b, c, d), d));
        prop_assert!(close(hermite(0.0, a, b, c, d), a) && close(hermite(1.0, a, b, c, d), c));
        prop_assert!(close(catmull_rom(0.0, a, b, c, d), b) && close(catmull_rom(1.0, a, b, c, d), c));
    }

    #[test]
    fn a_curve_is_the_same_backwards(t in share(), a in point(), b in point(), c in point(), d in point()) {
        prop_assert!(close(bezier_quadratic(t, a, b, c), bezier_quadratic(1.0 - t, c, b, a)));
        for curve in [bezier_cubic, catmull_rom, b_spline_cubic] {
            prop_assert!(close(curve(t, a, b, c, d), curve(1.0 - t, d, c, b, a)));
        }
        prop_assert!(close(hermite(t, a, b, c, d), hermite(1.0 - t, c, -d, a, -b)));
    }

    #[test]
    fn a_curve_stays_between_its_points(t in share(), a in point(), b in point(), c in point(), d in point()) {
        let (low, high) = (a.min(b).min(c).min(d) - 1e-4, a.max(b).max(c).max(d) + 1e-4);
        prop_assert!((low..=high).contains(&bezier_quadratic(t, a, b, c)));
        prop_assert!((low..=high).contains(&bezier_cubic(t, a, b, c, d)));
        prop_assert!((low..=high).contains(&b_spline_cubic(t, a, b, c, d)));
    }

    /// The same curve, written in three ways.
    #[test]
    fn curves_of_one_kind_can_be_written_as_another(t in share(), a in point(), b in point(), c in point(), d in point()) {
        prop_assert!(close(hermite(t, a, 3.0 * (b - a), d, 3.0 * (d - c)), bezier_cubic(t, a, b, c, d)));
        prop_assert!(close(hermite(t, b, (c - a) / 2.0, c, (d - b) / 2.0), catmull_rom(t, a, b, c, d)));
        let (near_a, near_c) = (a + (b - a) * 2.0 / 3.0, c + (b - c) * 2.0 / 3.0);
        prop_assert!(close(bezier_quadratic(t, a, b, c), bezier_cubic(t, a, near_a, near_c, c)));
    }

    #[test]
    fn one_piece_of_a_b_spline_ends_where_the_next_begins(a in point(), b in point(), c in point(), d in point(), e in point()) {
        prop_assert!(close(b_spline_cubic(1.0, a, b, c, d), b_spline_cubic(0.0, b, c, d, e)));
    }

    #[test]
    fn a_curve_in_space_is_three_curves(t in share(), a in point(), b in point(), c in point(), d in point()) {
        let (p, q, r, s) = ((a, b, c), (b, c, d), (c, d, a), (d, a, b));
        prop_assert_eq!(
            bezier_quadratic_3d(t, p, q, r),
            (bezier_quadratic(t, a, b, c), bezier_quadratic(t, b, c, d), bezier_quadratic(t, c, d, a))
        );
        let four = |curve: fn(f32, f32, f32, f32, f32) -> f32| (curve(t, a, b, c, d), curve(t, b, c, d, a), curve(t, c, d, a, b));
        prop_assert_eq!(bezier_cubic_3d(t, p, q, r, s), four(bezier_cubic));
        prop_assert_eq!(hermite_3d(t, p, q, r, s), four(hermite));
        prop_assert_eq!(catmull_rom_3d(t, p, q, r, s), four(catmull_rom));
        prop_assert_eq!(b_spline_cubic_3d(t, p, q, r, s), four(b_spline_cubic));
    }

    /// It turns by the same angle in every step, the short way, and never grows.
    #[test]
    fn turning_is_even(t in share(), from in turn(), to in turn()) {
        let between = slerp(t, from, to);
        prop_assert!(close(dot(between, between), 1.0));
        let whole = dot(from, to).abs().min(1.0).acos();
        prop_assert!((dot(from, between) - (t * whole).cos()).abs() < 5e-3);
        prop_assert!(dot(between, slerp(1.0 - t, to, from)).abs() > 1.0 - 2e-3);
    }

    #[test]
    fn a_length_is_found_again(a in point(), b in point(), c in point(), d in point(), part in numbers(0.05_f32..0.95)) {
        let length = bezier_cubic_arc_length(a, b, c, d, 64);
        prop_assume!(length > 0.5);
        prop_assert!(length >= (d - a).abs() - 1e-3);
        let (p, q, r, s) = ((a, 0.0, 0.0), (0.0, b, 0.0), (0.0, 0.0, c), (d, 0.0, 0.0));
        let deep = bezier_cubic_arc_length_3d(p, q, r, s, 64);
        prop_assert!(deep >= (d - a).abs() - 1e-3);
        // Along one side, the length in space is the plain one.
        prop_assert!(close(bezier_cubic_arc_length_3d((0.0, a, 0.0), (0.0, b, 0.0), (0.0, c, 0.0), (0.0, d, 0.0), 64), length));
        let t = bezier_cubic_t_at_length(a, b, c, d, length * part, 64, 20);
        let u = bezier_cubic_t_at_length_3d((0.0, 0.0, a), (0.0, 0.0, b), (0.0, 0.0, c), (0.0, 0.0, d), length * part, 64, 20);
        prop_assert!((0.0..=1.0).contains(&t) && (t - u).abs() < 1e-3, "{t} {u}");
    }

    /// On a line with even points, half of the length is half of the way.
    #[test]
    fn on_a_line_the_way_is_even(start in point(), step in numbers(0.25_f32..3.0), part in numbers(0.0_f32..1.0)) {
        let at = |n: f32| start + n * step;
        let t = bezier_cubic_t_at_length(at(0.0), at(1.0), at(2.0), at(3.0), 3.0 * step * part, 32, 20);
        prop_assert!(close(t, part), "{t}");
    }
}
