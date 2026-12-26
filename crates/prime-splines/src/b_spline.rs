//! Curves that are smooth but only come near their points.

/// Uniform cubic B-spline segment.
///
/// Evaluates one segment of a uniform cubic B-spline. The curve does NOT
/// pass through the control points (unlike Catmull-Rom). It is contained
/// within the convex hull of the four control points.
///
/// # Math
///
/// ```text
/// Basis matrix (1/6 factor applied):
///
/// [-1  3 -3  1]   [p0]
/// [ 3 -6  3  0] * [p1] * (1/6)
/// [-3  0  3  0]   [p2]
/// [ 1  4  1  0]   [p3]
///
/// B(t) = (1/6) * ((-t³+3t²-3t+1)·p0
///                +(3t³-6t²+4)·p1
///                +(-3t³+3t²+3t+1)·p2
///                + t³·p3)
/// ```
///
/// # Arguments
/// * `t`      — parameter in [0, 1]
/// * `p0..p3` — four consecutive control points
///
/// # Returns
/// Interpolated B-spline value.
///
/// # Edge cases
/// * `t = 0` → `(p0 + 4·p1 + p2) / 6` (knot value at start of segment)
/// * `t = 1` → `(p1 + 4·p2 + p3) / 6` (knot value at end of segment)
///
/// # Example
/// ```rust
/// use prime_splines::b_spline_cubic;
/// // Uniform points on a line → B-spline stays on that line
/// let v = b_spline_cubic(0.5, 0.0, 1.0, 2.0, 3.0);
/// assert!((v - 1.5).abs() < 1e-5);
/// ```
#[must_use]
pub fn b_spline_cubic(t: f32, p0: f32, p1: f32, p2: f32, p3: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    ((-t3 + 3.0 * t2 - 3.0 * t + 1.0) * p0
        + (3.0 * t3 - 6.0 * t2 + 4.0) * p1
        + (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) * p2
        + t3 * p3)
        / 6.0
}

/// Uniform cubic B-spline segment on `(x, y, z)` tuples.
///
/// # Example
/// ```rust
/// use prime_splines::b_spline_cubic_3d;
/// let p = b_spline_cubic_3d(0.5, (0.0,0.0,0.0), (1.0,0.0,0.0), (2.0,0.0,0.0), (3.0,0.0,0.0));
/// assert!((p.0 - 1.5).abs() < 1e-5);
/// ```
#[must_use]
pub fn b_spline_cubic_3d(
    t: f32,
    p0: (f32, f32, f32),
    p1: (f32, f32, f32),
    p2: (f32, f32, f32),
    p3: (f32, f32, f32),
) -> (f32, f32, f32) {
    (
        b_spline_cubic(t, p0.0, p1.0, p2.0, p3.0),
        b_spline_cubic(t, p0.1, p1.1, p2.1, p3.1),
        b_spline_cubic(t, p0.2, p1.2, p2.2, p3.2),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn b_spline_cubic_collinear_midpoint() {
        // Uniform collinear points → midpoint on the line
        let v = b_spline_cubic(0.5, 0.0, 1.0, 2.0, 3.0);
        assert!((v - 1.5).abs() < EPSILON, "v={v}");
    }

    #[test]
    fn b_spline_cubic_start_knot() {
        // At t=0: (p0 + 4*p1 + p2) / 6
        let expected = (0.0 + 4.0 * 1.0 + 2.0) / 6.0;
        let v = b_spline_cubic(0.0, 0.0, 1.0, 2.0, 3.0);
        assert!((v - expected).abs() < EPSILON, "v={v}, expected={expected}");
    }

    #[test]
    fn b_spline_cubic_end_knot() {
        // At t=1: (p1 + 4*p2 + p3) / 6
        let expected = (1.0 + 4.0 * 2.0 + 3.0) / 6.0;
        let v = b_spline_cubic(1.0, 0.0, 1.0, 2.0, 3.0);
        assert!((v - expected).abs() < EPSILON, "v={v}, expected={expected}");
    }

    #[test]
    fn b_spline_cubic_deterministic() {
        let a = b_spline_cubic(0.3, 0.0, 1.0, 2.0, 3.0);
        let b = b_spline_cubic(0.3, 0.0, 1.0, 2.0, 3.0);
        assert_eq!(a, b);
    }

    #[test]
    fn b_spline_cubic_3d_midpoint() {
        let p = b_spline_cubic_3d(
            0.5,
            (0.0, 0.0, 0.0),
            (1.0, 0.0, 0.0),
            (2.0, 0.0, 0.0),
            (3.0, 0.0, 0.0),
        );
        assert!((p.0 - 1.5).abs() < EPSILON);
    }

    #[test]
    fn b_spline_cubic_degenerate_returns_constant() {
        assert!((b_spline_cubic(0.5, 4.0, 4.0, 4.0, 4.0) - 4.0).abs() < EPSILON);
    }
}
