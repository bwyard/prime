//! Slopes and areas of a function.

/// Numerical derivative via central difference. `f'(x) ≈ (f(x+h) - f(x-h)) / 2h`.
///
/// More accurate than forward difference (O(h²) vs O(h) error).
/// For f32, use h ≈ 1e-3 to balance truncation and rounding error.
/// ```rust
/// # use prime_dynamics::derivative;
/// let d = derivative(|x| x * x, 3.0, 1e-3);
/// assert!((d - 6.0).abs() < 1e-3); // d/dx(x²) = 2x = 6 at x=3
/// ```
#[must_use]
pub fn derivative(f: fn(f32) -> f32, x: f32, h: f32) -> f32 {
    (f(x + h) - f(x - h)) / (2.0 * h)
}

/// Second derivative via central difference. `f''(x) ≈ (f(x+h) - 2f(x) + f(x-h)) / h²`.
///
/// For f32, use h ≈ 1e-2 to balance truncation and rounding error.
/// ```rust
/// # use prime_dynamics::derivative2;
/// let d2 = derivative2(|x| x * x * x, 2.0, 1e-2);
/// assert!((d2 - 12.0).abs() < 0.1); // d²/dx²(x³) = 6x = 12 at x=2
/// ```
#[must_use]
pub fn derivative2(f: fn(f32) -> f32, x: f32, h: f32) -> f32 {
    (f(x + h) - 2.0 * f(x) + f(x - h)) / (h * h)
}

/// Numerical gradient of a 2D function via central differences.
/// ```rust
/// # use prime_dynamics::gradient_2d;
/// let (gx, gy) = gradient_2d(|x, y| x * x + y * y, 3.0, 4.0, 1e-3);
/// assert!((gx - 6.0).abs() < 1e-3); // df/dx = 2x = 6
/// assert!((gy - 8.0).abs() < 1e-3); // df/dy = 2y = 8
/// ```
#[must_use]
pub fn gradient_2d(f: fn(f32, f32) -> f32, x: f32, y: f32, h: f32) -> (f32, f32) {
    let dx = (f(x + h, y) - f(x - h, y)) / (2.0 * h);
    let dy = (f(x, y + h) - f(x, y - h)) / (2.0 * h);
    (dx, dy)
}

/// Trapezoidal rule integration of f over [a, b] with n subdivisions.
///
/// `∫f(x)dx ≈ h/2 * (f(a) + 2*f(x₁) + 2*f(x₂) + ... + f(b))`
/// ```rust
/// # use prime_dynamics::integrate_trapezoidal;
/// let area = integrate_trapezoidal(|x| x * x, 0.0, 1.0, 1000);
/// assert!((area - 1.0/3.0).abs() < 1e-4);
/// ```
#[must_use]
pub fn integrate_trapezoidal(f: fn(f32) -> f32, a: f32, b: f32, n: usize) -> f32 {
    let h = (b - a) / n as f32;
    let interior: f32 = (1..n).map(|i| f(a + i as f32 * h)).sum();
    h * (f(a) / 2.0 + interior + f(b) / 2.0)
}

/// Simpson's rule integration of f over [a, b] with n subdivisions (n must be even).
///
/// `∫f(x)dx ≈ h/3 * (f(a) + 4*f(x₁) + 2*f(x₂) + 4*f(x₃) + ... + f(b))`
///
/// O(h⁴) error — much more accurate than trapezoidal for smooth functions.
/// ```rust
/// # use prime_dynamics::integrate_simpson;
/// let area = integrate_simpson(|x| x * x, 0.0, 1.0, 100);
/// assert!((area - 1.0/3.0).abs() < 1e-6);
/// ```
#[must_use]
pub fn integrate_simpson(f: fn(f32) -> f32, a: f32, b: f32, n: usize) -> f32 {
    let n = if n % 2 == 1 { n + 1 } else { n }; // ensure even
    let h = (b - a) / n as f32;
    let sum: f32 = (1..n)
        .map(|i| {
            let coeff = if i % 2 == 0 { 2.0 } else { 4.0 };
            coeff * f(a + i as f32 * h)
        })
        .sum();
    h / 3.0 * (f(a) + sum + f(b))
}

/// Adaptive Simpson's quadrature — automatically refines subdivisions
/// where the integrand varies rapidly.
///
/// O(h^4) per panel. Subdivides until |S_fine - S_coarse| < 15 * tol,
/// or max_depth is reached.
///
/// # Arguments
/// * `f` - Integrand
/// * `a`, `b` - Integration bounds
/// * `tol` - Error tolerance (e.g., 1e-6)
/// * `max_depth` - Maximum recursion depth (e.g., 20)
///
/// # Math
/// Uses the 3-point Simpson estimate S(a,b) = (b-a)/6 * (f(a) + 4*f(m) + f(b))
/// and compares against S(a,m) + S(m,b). Subdivides when they disagree.
/// ```rust
/// # use prime_dynamics::integrate_adaptive;
/// let area = integrate_adaptive(|x| x.sin(), 0.0, std::f32::consts::PI, 1e-6, 20);
/// assert!((area - 2.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn integrate_adaptive(f: fn(f32) -> f32, a: f32, b: f32, tol: f32, max_depth: u32) -> f32 {
    fn simpson(f: fn(f32) -> f32, a: f32, b: f32) -> f32 {
        let m = (a + b) / 2.0;
        (b - a) / 6.0 * (f(a) + 4.0 * f(m) + f(b))
    }

    // ADVANCE-EXCEPTION: recursion depth is bounded by max_depth
    fn recurse(f: fn(f32) -> f32, a: f32, b: f32, tol: f32, whole: f32, depth: u32) -> f32 {
        let m = (a + b) / 2.0;
        let left = simpson(f, a, m);
        let right = simpson(f, m, b);
        let refined = left + right;
        if depth == 0 || (refined - whole).abs() < 15.0 * tol {
            refined + (refined - whole) / 15.0 // Richardson extrapolation
        } else {
            let half_tol = tol / 2.0;
            recurse(f, a, m, half_tol, left, depth - 1)
                + recurse(f, m, b, half_tol, right, depth - 1)
        }
    }

    let whole = simpson(f, a, b);
    recurse(f, a, b, tol, whole, max_depth)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn derivative_x_squared() {
        let d = derivative(|x| x * x, 3.0, 1e-3);
        assert!((d - 6.0).abs() < 1e-3, "d={d}");
    }

    #[test]
    fn derivative_sin() {
        let d = derivative(f32::sin, 0.0, 1e-3);
        assert!((d - 1.0).abs() < 1e-3, "d={d}"); // cos(0) = 1
    }

    #[test]
    fn derivative2_x_cubed() {
        let d2 = derivative2(|x| x * x * x, 2.0, 1e-2);
        assert!((d2 - 12.0).abs() < 0.1, "d2={d2}"); // 6x = 12 at x=2
    }

    #[test]
    fn gradient_2d_paraboloid() {
        let (gx, gy) = gradient_2d(|x, y| x * x + y * y, 3.0, 4.0, 1e-3);
        assert!((gx - 6.0).abs() < 1e-3, "gx={gx}");
        assert!((gy - 8.0).abs() < 1e-3, "gy={gy}");
    }

    #[test]
    fn trapezoidal_x_squared() {
        let area = integrate_trapezoidal(|x| x * x, 0.0, 1.0, 1000);
        assert!((area - 1.0 / 3.0).abs() < 1e-4, "area={area}");
    }

    #[test]
    fn trapezoidal_sin() {
        let area = integrate_trapezoidal(f32::sin, 0.0, std::f32::consts::PI, 1000);
        assert!((area - 2.0).abs() < 1e-4, "area={area}");
    }

    #[test]
    fn simpson_x_squared() {
        let area = integrate_simpson(|x| x * x, 0.0, 1.0, 100);
        assert!((area - 1.0 / 3.0).abs() < 1e-6, "area={area}");
    }

    #[test]
    fn simpson_more_accurate_than_trapezoidal() {
        let true_val = 1.0_f32 / 3.0;
        let trap = integrate_trapezoidal(|x| x * x, 0.0, 1.0, 100);
        let simp = integrate_simpson(|x| x * x, 0.0, 1.0, 100);
        assert!((simp - true_val).abs() < (trap - true_val).abs());
    }

    #[test]
    fn adaptive_sin_over_pi() {
        let area = integrate_adaptive(f32::sin, 0.0, std::f32::consts::PI, 1e-6, 20);
        assert!((area - 2.0).abs() < 1e-5, "area={area}");
    }

    #[test]
    fn adaptive_x_squared() {
        let area = integrate_adaptive(|x| x * x, 0.0, 1.0, 1e-6, 20);
        assert!((area - 1.0 / 3.0).abs() < 1e-5, "area={area}");
    }

    #[test]
    fn adaptive_more_accurate_than_fixed_simpson() {
        // Integrate a rapidly varying function where adaptive should shine
        let f: fn(f32) -> f32 = |x| (10.0 * x).sin();
        let true_val = (1.0 - (10.0_f32).cos()) / 10.0;
        let adaptive = integrate_adaptive(f, 0.0, 1.0, 1e-6, 20);
        let fixed = integrate_simpson(f, 0.0, 1.0, 10); // same low panel count
        assert!(
            (adaptive - true_val).abs() < (fixed - true_val).abs(),
            "adaptive={adaptive} fixed={fixed} true={true_val}"
        );
    }

    #[test]
    fn adaptive_constant_function() {
        let area = integrate_adaptive(|_| 5.0, 0.0, 3.0, 1e-6, 20);
        assert!((area - 15.0).abs() < 1e-4, "area={area}");
    }

    #[test]
    fn adaptive_deterministic() {
        let a = integrate_adaptive(f32::sin, 0.0, 1.0, 1e-6, 20);
        let b = integrate_adaptive(f32::sin, 0.0, 1.0, 1e-6, 20);
        assert!((a - b).abs() < EPSILON);
    }
}
