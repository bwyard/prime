//! Every function for many numbers, next to what it was. The TypeScript package is tested with the same file.

use prime_dynamics::*;
use reference_values::{Case, cases, check};
use std::collections::BTreeMap;
use std::path::Path;

/// A curve with no symmetry, so that a mistake at one end is not undone at the other.
fn wave(x: f32) -> f32 {
    (1.3 * x).sin() + 0.4 * x
}

fn pull(t: f32, y: f32) -> f32 {
    (1.3 * t).cos() - 0.7 * y
}

fn swirl(t: f32, (x, y, z): (f32, f32, f32)) -> (f32, f32, f32) {
    (y - t, z - 0.5 * x, x * t - y)
}

fn list((x, y, z): (f32, f32, f32)) -> Vec<f32> {
    vec![x, y, z]
}

fn small<const N: usize>(function: impl Fn([f32; N]) -> Vec<f32>) -> Vec<Case> {
    cases(24, -2.0, 2.0, function)
}

fn systems() -> Vec<(&'static str, Vec<Case>)> {
    let duffing = |delta, alpha, beta, gamma, omega| DuffingParams {
        delta,
        alpha,
        beta,
        gamma,
        omega,
    };
    vec![
        (
            "lorenz_step, 10, 28, 2.5, 0.02",
            small(|[x, y, z]| list(lorenz_step((x, y, z), 10.0, 28.0, 2.5, 0.02))),
        ),
        (
            "rossler_step, 0.2, 0.3, 5.7, 0.1",
            small(|[x, y, z]| list(rossler_step((x, y, z), 0.2, 0.3, 5.7, 0.1))),
        ),
        (
            "duffing_step, 0.3, -1.1, 0.9, 0.5, 1.2, 0.3",
            small(|[x, v, t]| {
                let (x, v) = duffing_step((x, v), t, duffing(0.3, -1.1, 0.9, 0.5, 1.2), 0.3);
                vec![x, v]
            }),
        ),
        (
            "van_der_pol_step, 1.4, 0.3",
            small(|[x, v]| {
                let (x, v) = van_der_pol_step(x, v, 1.4, 0.3);
                vec![x, v]
            }),
        ),
        ("logistic", small(|[x, r]| vec![logistic(x, r)])),
        (
            "lotka_volterra_step, 1.1, 0.4, 0.3, 0.6, 0.1",
            small(|[x, y]| {
                let (x, y) = lotka_volterra_step(x, y, 1.1, 0.4, 0.3, 0.6, 0.1);
                vec![x, y]
            }),
        ),
        (
            "sir_step, 0.7, 0.3, 0.2",
            small(|[s, i, r]| list(sir_step(s, i, r, 0.7, 0.3, 0.2))),
        ),
        (
            "gray_scott_step, 0.04, 0.06, 0.5",
            small(|[u, v, a, b]| {
                let (u, v) = gray_scott_step(u, v, a, b, 0.04, 0.06, 0.5);
                vec![u, v]
            }),
        ),
    ]
}

fn steps() -> Vec<(&'static str, Vec<Case>)> {
    vec![
        (
            "rk4_step",
            small(|[y, t, dt]| vec![rk4_step(y, t, dt, pull)]),
        ),
        (
            "rk4_step3, 0.4",
            small(|[x, y, z, t]| list(rk4_step3((x, y, z), t, 0.4, swirl))),
        ),
        (
            "euler_step",
            small(|[y, t, dt]| vec![euler_step(y, t, dt, pull)]),
        ),
        (
            "derivative, 0.1",
            small(|[x]| vec![derivative(wave, x, 0.1)]),
        ),
        (
            "derivative2, 0.1",
            small(|[x]| vec![derivative2(wave, x, 0.1)]),
        ),
        (
            "gradient_2d, 0.1",
            small(|[x, y]| {
                let (a, b) = gradient_2d(|x, y| wave(x) * y + y * y, x, y, 0.1);
                vec![a, b]
            }),
        ),
        (
            "integrate_trapezoidal, 7",
            small(|[a, b]| vec![integrate_trapezoidal(wave, a, b, 7)]),
        ),
        (
            "integrate_simpson, 6",
            small(|[a, b]| vec![integrate_simpson(wave, a, b, 6)]),
        ),
        (
            "integrate_simpson, 7",
            small(|[a, b]| vec![integrate_simpson(wave, a, b, 7)]),
        ),
        (
            "integrate_adaptive, 0.001, 1",
            small(|[a, b]| vec![integrate_adaptive(wave, a, b, 1e-3, 1)]),
        ),
        (
            "rk45_adaptive, 0, 3, 1.5, 0.001",
            small(|[y]| {
                let (y, t, steps) = rk45_adaptive(y, 0.0, 3.0, 1.5, 1e-3, pull);
                vec![y, t, steps as f32]
            }),
        ),
        (
            "newton_raphson, 0.0001, 20",
            small(|[x]| vec![newton_raphson(|x| x * x * x + 2.0 * x - 1.0, x, 1e-4, 20).0]),
        ),
        (
            "bisection, 2, 0.01, 20",
            small(|[a]| {
                let (x, n) = bisection(|x| x * x * x + 2.0 * x - 9.0, a, 2.0, 1e-2, 20);
                vec![x, n as f32]
            }),
        ),
    ]
}

#[test]
fn the_results_are_what_they_were() {
    let now = systems()
        .into_iter()
        .chain(steps())
        .collect::<BTreeMap<_, _>>();
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
