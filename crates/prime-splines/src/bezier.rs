//! Bézier curves.

/// Quadratic Bezier interpolation (3 control points).
///
/// # Math
///
/// ```text
/// u = 1 - t
/// B(t) = u²·p0 + 2u·t·p1 + t²·p2
/// ```
///
/// # Arguments
/// * `t`  — parameter in [0, 1] (0 = p0, 1 = p2)
/// * `p0` — start point
/// * `p1` — control point
/// * `p2` — end point
///
/// # Returns
/// Interpolated value.
///
/// # Edge cases
/// * `t = 0` → `p0`
/// * `t = 1` → `p2`
///
/// # Example
/// ```rust
/// use prime_splines::bezier_quadratic;
/// let mid = bezier_quadratic(0.5, 0.0, 1.0, 0.0);
/// assert!((mid - 0.5).abs() < 1e-5);
/// ```
#[must_use]
pub fn bezier_quadratic(t: f32, p0: f32, p1: f32, p2: f32) -> f32 {
    let u = 1.0 - t;
    u * u * p0 + 2.0 * u * t * p1 + t * t * p2
}

/// Quadratic Bezier interpolation on `(x, y, z)` tuples.
///
/// Applies [`bezier_quadratic`] independently to each component.
///
/// # Example
/// ```rust
/// use prime_splines::bezier_quadratic_3d;
/// let (x, _, _) = bezier_quadratic_3d(0.5, (0.0, 0.0, 0.0), (1.0, 1.0, 1.0), (2.0, 0.0, 0.0));
/// assert!((x - 1.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn bezier_quadratic_3d(
    t: f32,
    p0: (f32, f32, f32),
    p1: (f32, f32, f32),
    p2: (f32, f32, f32),
) -> (f32, f32, f32) {
    (
        bezier_quadratic(t, p0.0, p1.0, p2.0),
        bezier_quadratic(t, p0.1, p1.1, p2.1),
        bezier_quadratic(t, p0.2, p1.2, p2.2),
    )
}

/// Cubic Bezier interpolation (4 control points).
///
/// # Math
///
/// ```text
/// u = 1 - t
/// B(t) = u³·p0 + 3u²t·p1 + 3ut²·p2 + t³·p3
/// ```
///
/// # Arguments
/// * `t`  — parameter in [0, 1]
/// * `p0` — start point
/// * `p1` — first control point
/// * `p2` — second control point
/// * `p3` — end point
///
/// # Returns
/// Interpolated value.
///
/// # Edge cases
/// * `t = 0` → `p0`
/// * `t = 1` → `p3`
///
/// # Example
/// ```rust
/// use prime_splines::bezier_cubic;
/// assert!((bezier_cubic(0.0, 1.0, 2.0, 3.0, 4.0) - 1.0).abs() < 1e-5);
/// assert!((bezier_cubic(1.0, 1.0, 2.0, 3.0, 4.0) - 4.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn bezier_cubic(t: f32, p0: f32, p1: f32, p2: f32, p3: f32) -> f32 {
    let u = 1.0 - t;
    u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3
}

/// Cubic Bezier interpolation on `(x, y, z)` tuples.
///
/// Applies [`bezier_cubic`] independently to each component.
///
/// # Example
/// ```rust
/// use prime_splines::bezier_cubic_3d;
/// let (x, _, _) = bezier_cubic_3d(0.0, (1.0, 0.0, 0.0), (2.0, 1.0, 0.0), (3.0, 1.0, 0.0), (4.0, 0.0, 0.0));
/// assert!((x - 1.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn bezier_cubic_3d(
    t: f32,
    p0: (f32, f32, f32),
    p1: (f32, f32, f32),
    p2: (f32, f32, f32),
    p3: (f32, f32, f32),
) -> (f32, f32, f32) {
    (
        bezier_cubic(t, p0.0, p1.0, p2.0, p3.0),
        bezier_cubic(t, p0.1, p1.1, p2.1, p3.1),
        bezier_cubic(t, p0.2, p1.2, p2.2, p3.2),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn bezier_quadratic_at_endpoints() {
        assert!((bezier_quadratic(0.0, 1.0, 2.0, 3.0) - 1.0).abs() < EPSILON);
        assert!((bezier_quadratic(1.0, 1.0, 2.0, 3.0) - 3.0).abs() < EPSILON);
    }

    #[test]
    fn bezier_quadratic_midpoint() {
        // Symmetric case: p0=0, p1=1, p2=0 → peak at t=0.5
        let peak = bezier_quadratic(0.5, 0.0, 1.0, 0.0);
        assert!((peak - 0.5).abs() < EPSILON);
    }

    #[test]
    fn bezier_quadratic_deterministic() {
        let a = bezier_quadratic(0.3, 0.0, 1.0, 2.0);
        let b = bezier_quadratic(0.3, 0.0, 1.0, 2.0);
        assert_eq!(a, b);
    }

    #[test]
    fn bezier_quadratic_3d_endpoints() {
        let p0 = (0.0, 0.0, 0.0);
        let p1 = (1.0, 1.0, 1.0);
        let p2 = (2.0, 0.0, 0.0);
        let start = bezier_quadratic_3d(0.0, p0, p1, p2);
        let end = bezier_quadratic_3d(1.0, p0, p1, p2);
        assert!((start.0 - 0.0).abs() < EPSILON);
        assert!((end.0 - 2.0).abs() < EPSILON);
    }

    #[test]
    fn bezier_cubic_at_endpoints() {
        assert!((bezier_cubic(0.0, 1.0, 2.0, 3.0, 4.0) - 1.0).abs() < EPSILON);
        assert!((bezier_cubic(1.0, 1.0, 2.0, 3.0, 4.0) - 4.0).abs() < EPSILON);
    }

    #[test]
    fn bezier_cubic_collinear_is_linear() {
        // When all four points are collinear (0, 1, 2, 3), the curve is linear
        let v = bezier_cubic(0.5, 0.0, 1.0, 2.0, 3.0);
        assert!((v - 1.5).abs() < EPSILON, "v={v}");
    }

    #[test]
    fn bezier_cubic_deterministic() {
        let a = bezier_cubic(0.4, 0.0, 1.0, 1.0, 0.0);
        let b = bezier_cubic(0.4, 0.0, 1.0, 1.0, 0.0);
        assert_eq!(a, b);
    }

    #[test]
    fn bezier_cubic_3d_endpoints() {
        let (p0, p1, p2, p3) = (
            (0.0, 0.0, 0.0),
            (1.0, 0.0, 0.0),
            (2.0, 0.0, 0.0),
            (3.0, 0.0, 0.0),
        );
        assert!((bezier_cubic_3d(0.0, p0, p1, p2, p3).0).abs() < EPSILON);
        assert!((bezier_cubic_3d(1.0, p0, p1, p2, p3).0 - 3.0).abs() < EPSILON);
    }

    #[test]
    fn bezier_quadratic_degenerate_returns_constant() {
        assert!((bezier_quadratic(0.5, 3.0, 3.0, 3.0) - 3.0).abs() < EPSILON);
    }

    #[test]
    fn bezier_cubic_degenerate_returns_constant() {
        assert!((bezier_cubic(0.5, 2.0, 2.0, 2.0, 2.0) - 2.0).abs() < EPSILON);
    }

    #[test]
    fn bezier_cubic_extrapolates_beyond_t1() {
        // t > 1 → extrapolation, result should be finite
        assert!(bezier_cubic(1.5, 0.0, 0.3, 0.7, 1.0).is_finite());
    }
}
