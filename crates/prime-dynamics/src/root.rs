//! Where a function is zero.

/// Newton-Raphson root finding. Finds x where f(x) ≈ 0.
///
/// Uses numerical derivative (central difference) for the Jacobian.
///
/// # Arguments
/// * `f` - Function to find root of
/// * `x0` - Initial guess
/// * `tol` - Convergence tolerance
/// * `max_iter` - Maximum iterations
///
/// # Returns
/// `(root, iterations)` — the root and how many steps it took.
/// ```rust
/// # use prime_dynamics::newton_raphson;
/// let (root, _iters) = newton_raphson(|x| x * x - 2.0, 1.0, 1e-6, 50);
/// assert!((root - std::f32::consts::SQRT_2).abs() < 1e-5);
/// ```
#[must_use]
pub fn newton_raphson(f: fn(f32) -> f32, x0: f32, tol: f32, max_iter: u32) -> (f32, u32) {
    // ADVANCE-EXCEPTION: convergence loop with bounded iteration
    let mut x = x0;
    for i in 0..max_iter {
        let fx = f(x);
        if fx.abs() < tol {
            return (x, i);
        }
        // Wide enough for the difference to be more than rounding.
        let h = 1e-3 * x.abs().max(1e-2);
        let dfx = (f(x + h) - f(x - h)) / (2.0 * h);
        if dfx.abs() < 1e-12 {
            return (x, i); // derivative too small, return best guess
        }
        x -= fx / dfx;
    }
    (x, max_iter)
}

/// Bisection root finding. Guaranteed convergence for continuous f with f(a)*f(b) < 0.
///
/// Slower than Newton but always converges. O(log((b-a)/tol)) iterations.
/// ```rust
/// # use prime_dynamics::bisection;
/// let (root, _iters) = bisection(|x| x * x - 2.0, 1.0, 2.0, 1e-6, 100);
/// assert!((root - std::f32::consts::SQRT_2).abs() < 1e-5);
/// ```
#[must_use]
pub fn bisection(f: fn(f32) -> f32, a: f32, b: f32, tol: f32, max_iter: u32) -> (f32, u32) {
    // ADVANCE-EXCEPTION: convergence loop
    let mut lo = a;
    let mut hi = b;
    let mut f_lo = f(lo);
    for i in 0..max_iter {
        let mid = (lo + hi) / 2.0;
        let f_mid = f(mid);
        if f_mid.abs() < tol || (hi - lo) < tol {
            return (mid, i);
        }
        if f_lo * f_mid < 0.0 {
            hi = mid;
        } else {
            lo = mid;
            f_lo = f_mid;
        }
    }
    ((lo + hi) / 2.0, max_iter)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn newton_sqrt2() {
        let (root, iters) = newton_raphson(|x| x * x - 2.0, 1.0, 1e-6, 50);
        assert!(
            (root - std::f32::consts::SQRT_2).abs() < 1e-5,
            "root={root}"
        );
        assert!(iters < 20, "iters={iters}");
    }

    #[test]
    fn newton_cube_root() {
        let (root, _) = newton_raphson(|x| x * x * x - 8.0, 1.0, 1e-6, 50);
        assert!((root - 2.0).abs() < 1e-4, "root={root}");
    }

    #[test]
    fn newton_converges_fast() {
        // Quadratic convergence — should find sqrt(2) in very few iterations
        let (_, iters) = newton_raphson(|x| x * x - 2.0, 1.0, 1e-6, 50);
        assert!(iters <= 10, "iters={iters} — Newton should converge fast");
    }

    #[test]
    fn newton_deterministic() {
        let a = newton_raphson(|x| x * x - 2.0, 1.0, 1e-6, 50);
        let b = newton_raphson(|x| x * x - 2.0, 1.0, 1e-6, 50);
        assert!((a.0 - b.0).abs() < EPSILON);
        assert_eq!(a.1, b.1);
    }

    #[test]
    fn bisection_sqrt2() {
        let (root, _) = bisection(|x| x * x - 2.0, 1.0, 2.0, 1e-6, 100);
        assert!(
            (root - std::f32::consts::SQRT_2).abs() < 1e-5,
            "root={root}"
        );
    }

    #[test]
    fn bisection_guaranteed_convergence() {
        // Bisection always converges if bracket is valid
        let (root, iters) = bisection(|x| x * x - 2.0, 0.0, 10.0, 1e-6, 100);
        assert!(
            (root - std::f32::consts::SQRT_2).abs() < 1e-5,
            "root={root}"
        );
        assert!(iters < 100, "iters={iters}");
    }

    #[test]
    fn bisection_cos_root() {
        // cos(x) = 0 in [1, 2] → x = π/2
        let (root, _) = bisection(f32::cos, 1.0, 2.0, 1e-6, 100);
        assert!(
            (root - std::f32::consts::FRAC_PI_2).abs() < 1e-5,
            "root={root}"
        );
    }

    #[test]
    fn bisection_deterministic() {
        let a = bisection(|x| x * x - 2.0, 1.0, 2.0, 1e-6, 100);
        let b = bisection(|x| x * x - 2.0, 1.0, 2.0, 1e-6, 100);
        assert!((a.0 - b.0).abs() < EPSILON);
        assert_eq!(a.1, b.1);
    }
}
