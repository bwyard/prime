//! Systems that never repeat.

use crate::rk4_step3;

/// Lorenz canonical sigma (Prandtl number) = 10.
pub const LORENZ_SIGMA: f32 = 10.0;

/// Lorenz canonical rho (Rayleigh number) = 28.
pub const LORENZ_RHO: f32 = 28.0;

/// Lorenz canonical beta (geometric factor) = 8/3.
pub const LORENZ_BETA: f32 = 8.0 / 3.0;

/// Advance the Lorenz attractor state by one RK4 step.
///
/// The Lorenz system (1963) is the canonical example of deterministic chaos.
/// Form uses it to drive procedural animation: x=lateral sway, y=vertical bob,
/// z=sagittal rotation.
///
/// # Math
///
/// ```text
/// dx/dt = σ(y - x)
/// dy/dt = x(ρ - z) - y
/// dz/dt = xy - βz
/// ```
///
/// # Arguments
/// * `state`  — `(x, y, z)` current attractor state
/// * `sigma`  — Prandtl number (typically 10.0)
/// * `rho`    — Rayleigh number (typically 28.0; chaos above ~24.74)
/// * `beta`   — geometric factor (typically 8/3 ≈ 2.667)
/// * `dt`     — time step (keep ≤ 0.01 for numerical stability)
///
/// # Returns
/// New `(x, y, z)` state.
///
/// # Edge cases
/// * `dt = 0` → returns `state` unchanged
///
/// # Example
/// ```rust
/// use prime_dynamics::{lorenz_step, LORENZ_SIGMA, LORENZ_RHO, LORENZ_BETA};
///
/// let s0 = (1.0_f32, 1.0_f32, 1.0_f32);
/// let s1 = lorenz_step(s0, LORENZ_SIGMA, LORENZ_RHO, LORENZ_BETA, 0.01);
/// assert!(s0 != s1);
/// ```
#[must_use]
pub fn lorenz_step(
    state: (f32, f32, f32),
    sigma: f32,
    rho: f32,
    beta: f32,
    dt: f32,
) -> (f32, f32, f32) {
    rk4_step3(state, 0.0, dt, |_t, (x, y, z)| {
        (sigma * (y - x), x * (rho - z) - y, x * y - beta * z)
    })
}

/// Advance the Rössler attractor state by one RK4 step.
///
/// Simpler single-scroll chaotic attractor, smoother than Lorenz.
///
/// # Math
///
/// ```text
/// dx/dt = -(y + z)
/// dy/dt = x + a*y
/// dz/dt = b + z*(x - c)
/// ```
///
/// # Arguments
/// * `state` — `(x, y, z)` current state
/// * `a`     — typically 0.2
/// * `b`     — typically 0.2
/// * `c`     — typically 5.7 (chaos above ~3.0)
/// * `dt`    — time step (keep ≤ 0.05)
///
/// # Returns
/// New `(x, y, z)` Rössler state.
///
/// # Example
/// ```rust
/// use prime_dynamics::rossler_step;
///
/// let s1 = rossler_step((1.0, 0.0, 0.0), 0.2, 0.2, 5.7, 0.01);
/// assert!(s1 != (1.0_f32, 0.0_f32, 0.0_f32));
/// ```
#[must_use]
pub fn rossler_step(state: (f32, f32, f32), a: f32, b: f32, c: f32, dt: f32) -> (f32, f32, f32) {
    rk4_step3(state, 0.0, dt, |_t, (x, y, z)| {
        (-(y + z), x + a * y, b + z * (x - c))
    })
}

/// Advance the Duffing oscillator state by one RK4 step.
///
/// Models a damped, driven nonlinear spring. State is `(position, velocity)`.
///
/// # Math
///
/// ```text
/// dx/dt = v
/// dv/dt = -δv - αx - βx³ + γcos(ωt)
/// ```
///
/// # Arguments
/// * `state` — `(x, v)` position and velocity
/// * `t`     — current time (seconds; used for driving term)
/// * `delta` — damping (typically 0.3)
/// * `alpha` — linear stiffness (typically -1.0)
/// * `beta`  — cubic stiffness (typically 1.0)
/// * `gamma` — driving amplitude (typically 0.37)
/// * `omega` — driving frequency (typically 1.2)
/// * `dt`    — time step
///
/// # Returns
/// New `(x, v)` state.
///
/// # Example
/// ```rust
/// use prime_dynamics::{duffing_step, DuffingParams};
///
/// let p = DuffingParams { delta: 0.3, alpha: -1.0, beta: 1.0, gamma: 0.37, omega: 1.2 };
/// let (_, v1) = duffing_step((0.0, 0.0), 0.0, p, 0.01);
/// assert!(v1.abs() > 0.0);
/// ```
/// Duffing oscillator parameters.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DuffingParams {
    /// Damping coefficient (typically 0.3)
    pub delta: f32,
    /// Linear stiffness (typically -1.0)
    pub alpha: f32,
    /// Cubic stiffness (typically 1.0)
    pub beta: f32,
    /// Driving amplitude (typically 0.37)
    pub gamma: f32,
    /// Driving frequency (typically 1.2)
    pub omega: f32,
}

/// One RK4 step of the Duffing oscillator: a spring that gets stiffer or softer as it stretches, driven by a cosine.
///
/// # Math
///   x″ = −δx′ − αx − βx³ + γ cos(ωt)
///
/// # Arguments
/// * `state` - `(x, v)`: position and velocity.
/// * `t` - Time at the start of the step.
///
/// # Returns
/// `(x, v)` after `dt`.
///
/// # Example
/// ```rust
/// use prime_dynamics::{DuffingParams, duffing_step};
/// // Without damping, drive or a cubic part it is a plain spring: x = cos(t).
/// let spring = DuffingParams { delta: 0.0, alpha: 1.0, beta: 0.0, gamma: 0.0, omega: 1.0 };
/// let (x, _) = (0..100).fold((1.0, 0.0), |s, n| duffing_step(s, n as f32 * 0.01, spring, 0.01));
/// assert!((x - 1.0_f32.cos()).abs() < 1e-4);
/// ```
#[must_use]
pub fn duffing_step(state: (f32, f32), t: f32, p: DuffingParams, dt: f32) -> (f32, f32) {
    let DuffingParams {
        delta,
        alpha,
        beta,
        gamma,
        omega,
    } = p;
    let deriv = |t: f32, (x, v): (f32, f32)| {
        (
            v,
            -delta * v - alpha * x - beta * x.powi(3) + gamma * (omega * t).cos(),
        )
    };

    let (x0, v0) = state;
    let (k1x, k1v) = deriv(t, state);
    let (k2x, k2v) = deriv(t + dt * 0.5, (x0 + dt * 0.5 * k1x, v0 + dt * 0.5 * k1v));
    let (k3x, k3v) = deriv(t + dt * 0.5, (x0 + dt * 0.5 * k2x, v0 + dt * 0.5 * k2v));
    let (k4x, k4v) = deriv(t + dt, (x0 + dt * k3x, v0 + dt * k3v));

    (
        x0 + dt / 6.0 * (k1x + 2.0 * k2x + 2.0 * k3x + k4x),
        v0 + dt / 6.0 * (k1v + 2.0 * k2v + 2.0 * k3v + k4v),
    )
}

/// Logistic map: x_{n+1} = r * x * (1 - x). Exhibits chaos for r > 3.57.
///
/// ```rust
/// # use prime_dynamics::logistic;
/// let x = logistic(0.5, 3.9);
/// assert!(x > 0.0 && x < 1.0);
/// ```
#[must_use]
pub fn logistic(x: f32, r: f32) -> f32 {
    r * x * (1.0 - x)
}

/// Van der Pol oscillator step via RK4.
///
/// `x'' - μ(1 - x²)x' + x = 0`
///
/// Relaxation oscillator — self-sustaining oscillations with nonlinear damping.
/// μ=0 is a simple harmonic oscillator. μ>0 exhibits limit cycle behavior.
/// ```rust
/// # use prime_dynamics::van_der_pol_step;
/// let (x, v) = van_der_pol_step(1.0, 0.0, 1.0, 0.01);
/// assert!(x.is_finite() && v.is_finite());
/// ```
#[must_use]
pub fn van_der_pol_step(x: f32, v: f32, mu: f32, dt: f32) -> (f32, f32) {
    // System: dx/dt = v, dv/dt = mu*(1-x²)*v - x
    let f = |_t: f32, state: (f32, f32)| -> (f32, f32) {
        let (x, v) = state;
        (v, mu * (1.0 - x * x) * v - x)
    };
    // RK4 for 2D system
    let k1 = f(0.0, (x, v));
    let k2 = f(0.0, (x + 0.5 * dt * k1.0, v + 0.5 * dt * k1.1));
    let k3 = f(0.0, (x + 0.5 * dt * k2.0, v + 0.5 * dt * k2.1));
    let k4 = f(0.0, (x + dt * k3.0, v + dt * k3.1));
    (
        x + dt / 6.0 * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0),
        v + dt / 6.0 * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn lorenz_step_moves_state() {
        let s0 = (1.0_f32, 1.0_f32, 1.0_f32);
        let s1 = lorenz_step(s0, LORENZ_SIGMA, LORENZ_RHO, LORENZ_BETA, 0.01);
        assert_ne!(s0, s1);
    }

    #[test]
    fn lorenz_step_zero_dt_no_change() {
        let s0 = (1.0_f32, 2.0_f32, 3.0_f32);
        let s1 = lorenz_step(s0, LORENZ_SIGMA, LORENZ_RHO, LORENZ_BETA, 0.0);
        assert_eq!(s0, s1);
    }

    #[test]
    fn lorenz_step_bounded_short_run() {
        let (x, y, z) = (0..1000).fold((1.0_f32, 1.0_f32, 1.0_f32), |s, _| {
            lorenz_step(s, LORENZ_SIGMA, LORENZ_RHO, LORENZ_BETA, 0.01)
        });
        assert!(
            x.abs() < 100.0 && y.abs() < 100.0 && z.abs() < 100.0,
            "x={x} y={y} z={z}"
        );
    }

    #[test]
    fn lorenz_step_deterministic() {
        let a = lorenz_step((1.0, 0.0, 0.0), LORENZ_SIGMA, LORENZ_RHO, LORENZ_BETA, 0.01);
        let b = lorenz_step((1.0, 0.0, 0.0), LORENZ_SIGMA, LORENZ_RHO, LORENZ_BETA, 0.01);
        assert_eq!(a, b);
    }

    #[test]
    fn lorenz_sensitive_to_initial_conditions() {
        // f32 precision limits sensitivity; use 1e-3 perturbation over 3000 steps
        let n = 3000;
        let s1 = (0..n).fold((1.0_f32, 1.0_f32, 1.0_f32), |s, _| {
            lorenz_step(s, LORENZ_SIGMA, LORENZ_RHO, LORENZ_BETA, 0.01)
        });
        let s2 = (0..n).fold((1.001_f32, 1.0_f32, 1.0_f32), |s, _| {
            lorenz_step(s, LORENZ_SIGMA, LORENZ_RHO, LORENZ_BETA, 0.01)
        });
        assert!((s1.0 - s2.0).abs() > 0.5, "Expected chaos divergence");
    }

    #[test]
    fn rossler_step_moves_state() {
        let s0 = (1.0_f32, 0.0_f32, 0.0_f32);
        let s1 = rossler_step(s0, 0.2, 0.2, 5.7, 0.01);
        assert_ne!(s0, s1);
    }

    #[test]
    fn rossler_step_bounded() {
        let (x, y, z) = (0..1000).fold((1.0_f32, 0.0_f32, 0.0_f32), |s, _| {
            rossler_step(s, 0.2, 0.2, 5.7, 0.01)
        });
        assert!(
            x.abs() < 50.0 && y.abs() < 50.0 && z.abs() < 50.0,
            "x={x} y={y} z={z}"
        );
    }

    #[test]
    fn rossler_step_deterministic() {
        let a = rossler_step((1.0, 0.0, 0.0), 0.2, 0.2, 5.7, 0.01);
        let b = rossler_step((1.0, 0.0, 0.0), 0.2, 0.2, 5.7, 0.01);
        assert_eq!(a, b);
    }

    #[test]
    fn duffing_step_nonzero_drive() {
        let (_, v1) = duffing_step(
            (0.0, 0.0),
            0.0,
            DuffingParams {
                delta: 0.3,
                alpha: -1.0,
                beta: 1.0,
                gamma: 0.37,
                omega: 1.2,
            },
            0.01,
        );
        assert!(v1.abs() > 0.0, "v1={v1}");
    }

    #[test]
    fn duffing_step_zero_dt() {
        let p = DuffingParams {
            delta: 0.3,
            alpha: -1.0,
            beta: 1.0,
            gamma: 0.37,
            omega: 1.2,
        };
        let s0 = (1.0_f32, 0.5_f32);
        let s1 = duffing_step(s0, 0.0, p, 0.0);
        assert!((s1.0 - s0.0).abs() < EPSILON && (s1.1 - s0.1).abs() < EPSILON);
    }

    #[test]
    fn duffing_step_deterministic() {
        let p = DuffingParams {
            delta: 0.3,
            alpha: -1.0,
            beta: 1.0,
            gamma: 0.37,
            omega: 1.2,
        };
        let a = duffing_step((1.0, 0.0), 0.5, p, 0.01);
        let b = duffing_step((1.0, 0.0), 0.5, p, 0.01);
        assert_eq!(a, b);
    }

    #[test]
    fn logistic_fixed_point_r2() {
        // r=2, x=0.5 is a fixed point: 2 * 0.5 * (1 - 0.5) = 0.5
        let x = logistic(0.5, 2.0);
        assert!((x - 0.5).abs() < EPSILON, "x={x}");
    }

    #[test]
    fn logistic_r4_stays_in_unit() {
        // r=4 is fully chaotic but maps [0,1] → [0,1]
        let x = (0..1000).fold(0.1_f32, |x, _| logistic(x, 4.0));
        assert!((0.0..=1.0).contains(&x), "x={x}");
    }

    #[test]
    fn logistic_deterministic() {
        let a = logistic(0.3, 3.7);
        let b = logistic(0.3, 3.7);
        assert!((a - b).abs() < EPSILON);
    }

    #[test]
    fn logistic_zero_input() {
        // x=0 is always a fixed point regardless of r
        let x = logistic(0.0, 3.9);
        assert!((x).abs() < EPSILON, "x={x}");
    }

    #[test]
    fn van_der_pol_mu_zero_is_harmonic() {
        // mu=0: simple harmonic oscillator, energy conserved
        let (x, v) = (0..10000).fold((1.0_f32, 0.0_f32), |(x, v), _| {
            van_der_pol_step(x, v, 0.0, 0.001)
        });
        let energy = x * x + v * v;
        assert!((energy - 1.0).abs() < 0.01, "energy={energy}");
    }

    #[test]
    fn van_der_pol_limit_cycle() {
        // mu>0: should converge to limit cycle (bounded amplitude)
        let (x, v) = (0..50000).fold((0.1_f32, 0.0_f32), |(x, v), _| {
            van_der_pol_step(x, v, 1.0, 0.001)
        });
        assert!(
            x.abs() < 3.0 && v.abs() < 5.0,
            "x={x}, v={v} — should be bounded"
        );
    }

    #[test]
    fn van_der_pol_deterministic() {
        let a = van_der_pol_step(1.0, 0.0, 1.0, 0.01);
        let b = van_der_pol_step(1.0, 0.0, 1.0, 0.01);
        assert_eq!(a, b);
    }
}
