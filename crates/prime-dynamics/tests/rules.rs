//! What holds for every number.

#![expect(clippy::float_cmp, reason = "the values are exact")]

use prime_dynamics::*;
use proptest::prelude::*;
use random_numbers::numbers;

/// Where `x³ + 2x − 1` is 0.
const ROOT: f32 = 0.453_397_65;

fn close(a: f32, b: f32, by: f32) -> bool {
    (a - b).abs() <= by
}

#[test]
fn an_equation_without_an_answer_still_ends() {
    let (y, ..) = rk45_adaptive(1.0, 0.0, 1.0, 0.1, 1e-6, |_, _| f32::NAN);
    assert!(y.is_nan());
    // It grows without end before the time is over.
    let (y, ..) = rk45_adaptive(1.0, 0.0, 2.0, 0.1, 1e-3, |_, y| y * y);
    assert!(!y.is_finite() || y > 1e3, "{y}");
}

#[test]
fn a_root_far_from_zero_is_found() {
    let (root, steps) = newton_raphson(|x| x * x - 1_000_000.0, 3_000.0, 1.0, 50);
    assert!(
        close(root, 1_000.0, 1e-2) && steps < 9,
        "{root} after {steps}"
    );
}

#[test]
fn a_search_that_is_cut_short_gives_its_best_guess() {
    // 1 to 5, then 1 to 3, then 2 to 3.
    assert_eq!(bisection(|x| x - 2.9, 1.0, 5.0, 0.0, 2), (2.5, 2));
    // It never gets close enough, so only the depth ends it.
    assert!(integrate_adaptive(|_| f32::NAN, 0.0, 1.0, 1e-3, 3).is_nan());
    // A coarse answer is enough, so it looks no deeper than the first halves.
    let wave = |x: f32| 3.0 + (3.0 * x).sin();
    assert_eq!(
        integrate_adaptive(wave, 0.0, 2.0, 0.1, 6),
        integrate_adaptive(wave, 0.0, 2.0, 0.1, 0)
    );
}

/// Its three resting places are known: with the usual numbers, two of them are at a height of 27.
#[test]
fn the_usual_lorenz_system_rests_where_it_should() {
    let side = (LORENZ_BETA * (LORENZ_RHO - 1.0)).sqrt();
    assert!(close(side, 72.0_f32.sqrt(), 1e-5));
    let (x, y, z) = lorenz_step(
        (side, side, 27.0),
        LORENZ_SIGMA,
        LORENZ_RHO,
        LORENZ_BETA,
        0.01,
    );
    assert!(close(x, side, 1e-4) && close(y, side, 1e-4) && close(z, 27.0, 1e-4));
}

#[test]
fn a_plant_grows_by_its_rules() {
    let rules = [
        LRule {
            symbol: 'A',
            replacement: "AB",
        },
        LRule {
            symbol: 'B',
            replacement: "A",
        },
    ];
    let sizes: Vec<usize> = (0..8)
        .map(|n| lsystem_generate("A", &rules, n).len())
        .collect();
    assert_eq!(sizes, [1, 2, 3, 5, 8, 13, 21, 34]);
    assert_eq!(lsystem_generate("A-B", &rules, 2), "ABA-AB");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    /// The step is exact when the change is a square of time: it has to weigh the start, the middle and the end right.
    #[test]
    fn a_step_follows_a_cube_exactly(y in numbers(-3.0_f32..3.0), t in numbers(-2.0_f32..2.0), dt in numbers(-1.0_f32..1.0)) {
        let end = y + (t + dt).powi(3) - t.powi(3);
        prop_assert!(close(rk4_step(y, t, dt, |t, _| 3.0 * t * t), end, 1e-3));
        let (a, b, c) = rk4_step3((y, -y, 1.0), t, dt, |t, _| (3.0 * t * t, 2.0 * t, 1.0));
        prop_assert!(close(a, end, 1e-3) && close(b, -y + (t + dt).powi(2) - t * t, 1e-3) && close(c, 1.0 + dt, 1e-5));
    }

    #[test]
    fn a_step_in_space_is_three_steps(x in numbers(-3.0_f32..3.0), y in numbers(-3.0_f32..3.0), z in numbers(-3.0_f32..3.0), t in numbers(-2.0_f32..2.0), dt in numbers(0.0_f32..0.5)) {
        let (f, g, h) = (|t: f32, x: f32| t - x, |t: f32, y: f32| t * y, |_: f32, z: f32| 1.0 - z * z / 9.0);
        let (a, b, c) = rk4_step3((x, y, z), t, dt, |t, (x, y, z)| (f(t, x), g(t, y), h(t, z)));
        prop_assert!(close(a, rk4_step(x, t, dt, f), 1e-4));
        prop_assert!(close(b, rk4_step(y, t, dt, g), 1e-4));
        prop_assert!(close(c, rk4_step(z, t, dt, h), 1e-4));
    }

    /// Without friction and push both are a plain swing, which goes round in a circle.
    #[test]
    fn a_swing_goes_round(x in numbers(-2.0_f32..2.0), v in numbers(-2.0_f32..2.0), dt in numbers(0.0_f32..0.3)) {
        let (s, c) = dt.sin_cos();
        let (end_x, end_v) = (c * x + s * v, c * v - s * x);
        let plain = DuffingParams { delta: 0.0, alpha: 1.0, beta: 0.0, gamma: 0.0, omega: 1.0 };
        for (a, b) in [van_der_pol_step(x, v, 0.0, dt), duffing_step((x, v), 0.0, plain, dt)] {
            prop_assert!(close(a, end_x, 1e-3) && close(b, end_v, 1e-3));
        }
    }

    #[test]
    fn nobody_is_lost_in_an_epidemic(s in numbers(0.0_f32..1.0), i in numbers(0.0_f32..1.0), r in numbers(0.0_f32..1.0), beta in numbers(0.0_f32..2.0), gamma in numbers(0.0_f32..2.0), dt in numbers(0.0_f32..0.5)) {
        let (a, b, c) = sir_step(s, i, r, beta, gamma, dt);
        prop_assert!(close(a + b + c, s + i + r, 1e-5));
        prop_assert!(a <= s && c >= r);
    }

    #[test]
    fn a_balance_stays_a_balance(alpha in numbers(0.1_f32..2.0), beta in numbers(0.1_f32..2.0), delta in numbers(0.1_f32..2.0), gamma in numbers(0.1_f32..2.0), dt in numbers(0.0_f32..0.5)) {
        let (x, y) = (gamma / delta, alpha / beta);
        let (a, b) = lotka_volterra_step(x, y, alpha, beta, delta, gamma, dt);
        prop_assert!(close(a, x, 1e-3) && close(b, y, 1e-3));
        prop_assert_eq!(gray_scott_step(1.0, 0.0, 0.0, 0.0, alpha, beta, dt), (1.0, 0.0));
        let still = (rho_balance(alpha), rho_balance(alpha), alpha);
        let (p, q, r) = lorenz_step(still, 10.0, alpha + 1.0, 1.0, dt / 10.0);
        prop_assert!(close(p, still.0, 1e-3) && close(q, still.1, 1e-3) && close(r, still.2, 1e-3));
    }

    #[test]
    fn slopes_and_areas_of_simple_curves_are_exact(x in numbers(-2.0_f32..2.0), a in numbers(-2.0_f32..2.0), b in numbers(-2.0_f32..2.0), half in 1_usize..9) {
        let n = 2 * half;
        prop_assert!(close(derivative(|x| 3.0 * x * x - x, x, 0.25), 6.0 * x - 1.0, 1e-3));
        prop_assert!(close(derivative2(|x| x * x * x - x * x, x, 0.25), 6.0 * x - 2.0, 1e-3));
        let (dx, dy) = gradient_2d(|x, y| x * y + 2.0 * y * y, x, a, 0.25);
        prop_assert!(close(dx, a, 1e-3) && close(dy, x + 4.0 * a, 1e-3));
        let line = 1.5 * (b * b - a * a) - (b - a);
        prop_assert!(close(integrate_trapezoidal(|x| 3.0 * x - 1.0, a, b, n), line, 1e-3));
        let cube = b.powi(4) - a.powi(4) + (b - a);
        let curve = |x: f32| 4.0 * x * x * x + 1.0;
        prop_assert!(close(integrate_simpson(curve, a, b, n), cube, 2e-3));
        // An odd number of pieces is made even.
        prop_assert_eq!(integrate_simpson(curve, a, b, n - 1), integrate_simpson(curve, a, b, n));
        prop_assert!(close(integrate_adaptive(curve, a, b, 1e-4, 8), cube, 2e-3));
    }

    #[test]
    fn a_careful_walk_arrives_where_it_should(y in numbers(-3.0_f32..3.0), end in numbers(0.1_f32..4.0), first in numbers(0.01_f32..2.0)) {
        let (found, t, steps) = rk45_adaptive(y, 0.0, end, first, 1e-4, |_, y| -y);
        prop_assert!(close(found, y * (-end).exp(), 2e-3), "{found}");
        prop_assert!(close(t, end, 1e-5) && steps > 0);
    }

    #[test]
    fn a_root_is_found_from_anywhere(start in numbers(-3.0_f32..3.0), low in numbers(-5.0_f32..0.0), high in numbers(1.0_f32..5.0)) {
        let curve = |x: f32| x * x * x + 2.0 * x - 1.0;
        prop_assert!(close(newton_raphson(curve, start, 1e-4, 50).0, ROOT, 1e-3));
        prop_assert!(close(bisection(curve, low, high, 1e-4, 50).0, ROOT, 1e-3));
        // Upside down as well.
        prop_assert!(close(bisection(|x| 1.0 - 2.0 * x - x * x * x, low, high, 1e-4, 50).0, ROOT, 1e-3));
    }
}

/// Where the Lorenz system stands still, with `beta` 1 and `rho` one more than `z`.
fn rho_balance(z: f32) -> f32 {
    z.sqrt()
}
