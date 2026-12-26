//! Steps along any equation.

/// Advance a scalar state by one 4th-order Runge-Kutta step.
///
/// # Math
///
/// ```text
/// k1 = f(t,        s)
/// k2 = f(t + dt/2, s + dt/2 * k1)
/// k3 = f(t + dt/2, s + dt/2 * k2)
/// k4 = f(t + dt,   s + dt   * k3)
/// s' = s + dt/6 * (k1 + 2*k2 + 2*k3 + k4)
/// ```
///
/// # Arguments
/// * `state` — current scalar state
/// * `t`     — current time (seconds)
/// * `dt`    — time step (seconds)
/// * `f`     — derivative `f(t, state) → ds/dt`
///
/// # Returns
/// New state after one RK4 step.
///
/// # Example
/// ```rust
/// use prime_dynamics::rk4_step;
///
/// // Exponential decay: ds/dt = -s → s(t) = e^(-t)
/// let s1 = rk4_step(1.0_f32, 0.0, 0.01, |_t, s| -s);
/// assert!((s1 - (-0.01_f32).exp()).abs() < 1e-6);
/// ```
#[must_use]
pub fn rk4_step(state: f32, t: f32, dt: f32, f: impl Fn(f32, f32) -> f32) -> f32 {
    let k1 = f(t, state);
    let k2 = f(t + dt * 0.5, state + dt * 0.5 * k1);
    let k3 = f(t + dt * 0.5, state + dt * 0.5 * k2);
    let k4 = f(t + dt, state + dt * k3);
    state + dt / 6.0 * (k1 + 2.0 * k2 + 2.0 * k3 + k4)
}

/// Advance a `(x, y, z)` state by one 4th-order Runge-Kutta step.
///
/// Used for 3D dynamical systems like Lorenz, Rössler, and Duffing.
///
/// # Arguments
/// * `state` — `(x, y, z)` current state
/// * `t`     — current time (seconds)
/// * `dt`    — time step (seconds)
/// * `f`     — derivative `f(t, (x,y,z)) → (dx, dy, dz)`
///
/// # Returns
/// New `(x, y, z)` state after one RK4 step.
///
/// # Example
/// ```rust
/// use prime_dynamics::rk4_step3;
///
/// // Circular motion in the XY plane
/// let (x1, y1, _) = rk4_step3((1.0, 0.0, 0.0), 0.0, 0.01, |_t, (x, y, _z)| (-y, x, 0.0));
/// assert!((x1*x1 + y1*y1 - 1.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn rk4_step3(
    state: (f32, f32, f32),
    t: f32,
    dt: f32,
    f: impl Fn(f32, (f32, f32, f32)) -> (f32, f32, f32),
) -> (f32, f32, f32) {
    let add =
        |(ax, ay, az): (f32, f32, f32), (bx, by, bz): (f32, f32, f32)| (ax + bx, ay + by, az + bz);
    let scale = |(dx, dy, dz): (f32, f32, f32), s: f32| (dx * s, dy * s, dz * s);

    let k1 = f(t, state);
    let k2 = f(t + dt * 0.5, add(state, scale(k1, dt * 0.5)));
    let k3 = f(t + dt * 0.5, add(state, scale(k2, dt * 0.5)));
    let k4 = f(t + dt, add(state, scale(k3, dt)));

    let (sx, sy, sz) = state;
    let (k1x, k1y, k1z) = k1;
    let (k2x, k2y, k2z) = k2;
    let (k3x, k3y, k3z) = k3;
    let (k4x, k4y, k4z) = k4;
    (
        sx + dt / 6.0 * (k1x + 2.0 * k2x + 2.0 * k3x + k4x),
        sy + dt / 6.0 * (k1y + 2.0 * k2y + 2.0 * k3y + k4y),
        sz + dt / 6.0 * (k1z + 2.0 * k2z + 2.0 * k3z + k4z),
    )
}

/// Advance a scalar state by one forward Euler step.
///
/// First-order accuracy. Use [`rk4_step`] for higher precision.
///
/// # Arguments
/// * `state` — current scalar state
/// * `t`     — current time
/// * `dt`    — time step
/// * `f`     — derivative `f(t, state) → ds/dt`
///
/// # Returns
/// `state + dt * f(t, state)`
///
/// # Example
/// ```rust
/// use prime_dynamics::euler_step;
///
/// let s1 = euler_step(1.0_f32, 0.0, 0.1, |_t, _s| -1.0);
/// assert!((s1 - 0.9).abs() < 1e-6);
/// ```
#[must_use]
pub fn euler_step(state: f32, t: f32, dt: f32, f: impl Fn(f32, f32) -> f32) -> f32 {
    state + dt * f(t, state)
}

/// Dormand-Prince RK45 adaptive ODE solver.
///
/// Automatically adjusts step size to maintain error within tolerance.
/// Uses two RK evaluations (4th and 5th order) to estimate local error.
///
/// # Arguments
/// * `state` - Initial state
/// * `t0` - Start time
/// * `t_end` - End time
/// * `dt_initial` - Initial step size guess
/// * `tol` - Error tolerance per step
/// * `f` - ODE right-hand side: dy/dt = f(t, y)
///
/// # Returns
/// `(final_state, final_time, steps_taken)` — state at t_end with step count. When `f` grows without end or gives no
/// number, it stops after 100,000 steps, and `final_time` is before `t_end`.
/// ```rust
/// # use prime_dynamics::rk45_adaptive;
/// // dy/dt = -y, exact solution y = exp(-t)
/// let (y, t, steps) = rk45_adaptive(1.0, 0.0, 1.0, 0.1, 1e-6, |_t, y| -y);
/// assert!((y - (-1.0_f32).exp()).abs() < 1e-4);
/// assert!((t - 1.0).abs() < 1e-6);
/// assert!(steps > 0);
/// ```
#[must_use]
pub fn rk45_adaptive(
    state: f32,
    t0: f32,
    t_end: f32,
    dt_initial: f32,
    tol: f32,
    f: impl Fn(f32, f32) -> f32,
) -> (f32, f32, u32) {
    // Dormand-Prince coefficients (Butcher tableau)
    let a2 = 1.0 / 5.0;
    let a3 = 3.0 / 10.0;
    let a4 = 4.0 / 5.0;
    let a5 = 8.0 / 9.0;

    let b21 = 1.0 / 5.0;
    let b31 = 3.0 / 40.0;
    let b32 = 9.0 / 40.0;
    let b41 = 44.0 / 45.0;
    let b42 = -56.0 / 15.0;
    let b43 = 32.0 / 9.0;
    let b51 = 19372.0 / 6561.0;
    let b52 = -25360.0 / 2187.0;
    let b53 = 64448.0 / 6561.0;
    let b54 = -212.0 / 729.0;
    let b61 = 9017.0 / 3168.0;
    let b62 = -355.0 / 33.0;
    let b63 = 46732.0 / 5247.0;
    let b64 = 49.0 / 176.0;
    let b65 = -5103.0 / 18656.0;

    // 5th order weights
    let c1 = 35.0 / 384.0;
    let c3 = 500.0 / 1113.0;
    let c4 = 125.0 / 192.0;
    let c5 = -2187.0 / 6784.0;
    let c6 = 11.0 / 84.0;

    // 4th order weights (for error estimate)
    let d1 = 5179.0 / 57600.0;
    let d3 = 7571.0 / 16695.0;
    let d4 = 393.0 / 640.0;
    let d5 = -92097.0 / 339_200.0;
    let d6 = 187.0 / 2100.0;
    let d7 = 1.0 / 40.0;

    // ADVANCE-EXCEPTION: adaptive step loop with bounded iteration
    let mut y = state;
    let mut t = t0;
    let mut dt = dt_initial;
    let mut steps = 0u32;
    let max_steps = 100_000u32;

    while t < t_end && steps < max_steps {
        let dt_actual = dt.min(t_end - t);

        let k1 = f(t, y);
        let k2 = f(t + a2 * dt_actual, y + dt_actual * b21 * k1);
        let k3 = f(t + a3 * dt_actual, y + dt_actual * (b31 * k1 + b32 * k2));
        let k4 = f(
            t + a4 * dt_actual,
            y + dt_actual * (b41 * k1 + b42 * k2 + b43 * k3),
        );
        let k5 = f(
            t + a5 * dt_actual,
            y + dt_actual * (b51 * k1 + b52 * k2 + b53 * k3 + b54 * k4),
        );
        let k6 = f(
            t + dt_actual,
            y + dt_actual * (b61 * k1 + b62 * k2 + b63 * k3 + b64 * k4 + b65 * k5),
        );

        // 5th order solution
        let y5 = y + dt_actual * (c1 * k1 + c3 * k3 + c4 * k4 + c5 * k5 + c6 * k6);

        // 4th order solution (for error estimate)
        let k7 = f(t + dt_actual, y5);
        let y4 = y + dt_actual * (d1 * k1 + d3 * k3 + d4 * k4 + d5 * k5 + d6 * k6 + d7 * k7);

        let apart = (y5 - y4).abs();
        // Not a number is no step at all, so try a shorter one.
        let error = if apart.is_nan() { f32::INFINITY } else { apart };

        if error <= tol || dt_actual <= 1e-10 {
            // Accept step
            y = y5;
            t += dt_actual;
            steps += 1;
        }

        // Adjust step size
        if error > 0.0 {
            let factor = 0.9 * (tol / error).powf(0.2);
            dt = dt_actual * factor.clamp(0.1, 5.0);
        }
    }

    (y, t, steps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn rk4_exponential_decay() {
        let s = (0..100).fold(1.0_f32, |s, i| {
            rk4_step(s, i as f32 * 0.01, 0.01, |_t, x| -x)
        });
        assert!((s - (-1.0_f32).exp()).abs() < EPSILON, "s={s}");
    }

    #[test]
    fn rk4_zero_dt_no_change() {
        let s = rk4_step(3.15_f32, 0.0, 0.0, |_t, x| -x);
        assert!((s - 3.15).abs() < EPSILON);
    }

    #[test]
    fn rk4_constant_derivative() {
        let s = rk4_step(0.0_f32, 0.0, 1.0, |_t, _s| 1.0);
        assert!((s - 1.0).abs() < EPSILON);
    }

    #[test]
    fn rk4_deterministic() {
        let a = rk4_step(1.0_f32, 0.0, 0.01, |_t, x| -x);
        let b = rk4_step(1.0_f32, 0.0, 0.01, |_t, x| -x);
        assert!((a - b).abs() < EPSILON);
    }

    #[test]
    fn rk4_step3_circular_motion_radius() {
        let (x, y, _) = (0..1000).fold((1.0_f32, 0.0_f32, 0.0_f32), |s, i| {
            rk4_step3(s, i as f32 * 0.01, 0.01, |_t, (x, y, _z)| (-y, x, 0.0))
        });
        let r = (x * x + y * y).sqrt();
        assert!((r - 1.0).abs() < 1e-3, "radius={r}");
    }

    #[test]
    fn rk4_step3_zero_dt() {
        let s = rk4_step3((1.0, 2.0, 3.0), 0.0, 0.0, |_t, s| s);
        assert_eq!(s, (1.0_f32, 2.0_f32, 3.0_f32));
    }

    #[test]
    fn rk4_step3_deterministic() {
        let f = |_t: f32, (x, y, z): (f32, f32, f32)| (y - x, x - z, z - y);
        let a = rk4_step3((1.0, 0.5, -0.5), 0.0, 0.01, f);
        let b = rk4_step3((1.0, 0.5, -0.5), 0.0, 0.01, f);
        assert_eq!(a, b);
    }

    #[test]
    fn euler_step_linear() {
        let s = euler_step(1.0_f32, 0.0, 0.1, |_t, _s| -1.0);
        assert!((s - 0.9).abs() < EPSILON);
    }

    #[test]
    fn euler_step_zero_dt() {
        let s = euler_step(5.0_f32, 0.0, 0.0, |_t, x| x * 100.0);
        assert!((s - 5.0).abs() < EPSILON);
    }

    #[test]
    fn euler_step_deterministic() {
        let a = euler_step(1.0_f32, 0.5, 0.01, |t, s| t - s);
        let b = euler_step(1.0_f32, 0.5, 0.01, |t, s| t - s);
        assert!((a - b).abs() < EPSILON);
    }

    #[test]
    fn rk45_exponential_decay() {
        let (y, t, steps) = rk45_adaptive(1.0, 0.0, 1.0, 0.1, 1e-6, |_t, y| -y);
        assert!((y - (-1.0_f32).exp()).abs() < 1e-4, "y={y}");
        assert!((t - 1.0).abs() < 1e-6, "t={t}");
        assert!(steps > 0, "steps={steps}");
    }

    #[test]
    fn rk45_linear_ode() {
        // dy/dt = 1 → y = t + y0
        let (y, t, _) = rk45_adaptive(0.0, 0.0, 2.0, 0.1, 1e-6, |_t, _y| 1.0);
        assert!((y - 2.0).abs() < 1e-4, "y={y}");
        assert!((t - 2.0).abs() < 1e-6, "t={t}");
    }

    #[test]
    fn rk45_reasonable_step_count() {
        // For a smooth ODE, should not take an absurd number of steps
        let (_, _, steps) = rk45_adaptive(1.0, 0.0, 1.0, 0.1, 1e-6, |_t, y| -y);
        assert!(steps < 1000, "steps={steps} — too many for smooth ODE");
    }

    #[test]
    fn rk45_deterministic() {
        let a = rk45_adaptive(1.0, 0.0, 1.0, 0.1, 1e-6, |_t, y| -y);
        let b = rk45_adaptive(1.0, 0.0, 1.0, 0.1, 1e-6, |_t, y| -y);
        assert!((a.0 - b.0).abs() < EPSILON);
        assert_eq!(a.2, b.2);
    }
}
