//! Curves with a given slope at both ends.

/// Cubic Hermite interpolation: endpoints and tangents.
///
/// # Math
///
/// ```text
/// h00(t) =  2t³ - 3t² + 1
/// h10(t) =   t³ - 2t² + t
/// h01(t) = -2t³ + 3t²
/// h11(t) =   t³ -  t²
///
/// h(t) = h00·p0 + h10·m0 + h01·p1 + h11·m1
/// ```
///
/// # Arguments
/// * `t`  — parameter in [0, 1]
/// * `p0` — value at t=0
/// * `m0` — tangent (derivative) at t=0
/// * `p1` — value at t=1
/// * `m1` — tangent (derivative) at t=1
///
/// # Returns
/// Interpolated value.
///
/// # Edge cases
/// * `t = 0` → `p0`
/// * `t = 1` → `p1`
///
/// # Example
/// ```rust
/// use prime_splines::hermite;
/// // Straight line — tangents chosen so it passes linearly
/// let v = hermite(0.5, 0.0, 1.0, 1.0, 1.0);
/// assert!((v - 0.5).abs() < 1e-5);
/// ```
#[must_use]
pub fn hermite(t: f32, p0: f32, m0: f32, p1: f32, m1: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    h00 * p0 + h10 * m0 + h01 * p1 + h11 * m1
}

/// Cubic Hermite interpolation on `(x, y, z)` tuples.
///
/// # Example
/// ```rust
/// use prime_splines::hermite_3d;
/// let (x, _, _) = hermite_3d(0.0, (0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 0.0, 0.0));
/// assert!(x.abs() < 1e-5);
/// ```
#[must_use]
pub fn hermite_3d(
    t: f32,
    p0: (f32, f32, f32),
    m0: (f32, f32, f32),
    p1: (f32, f32, f32),
    m1: (f32, f32, f32),
) -> (f32, f32, f32) {
    (
        hermite(t, p0.0, m0.0, p1.0, m1.0),
        hermite(t, p0.1, m0.1, p1.1, m1.1),
        hermite(t, p0.2, m0.2, p1.2, m1.2),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn hermite_at_endpoints() {
        assert!((hermite(0.0, 1.0, 2.0, 5.0, 2.0) - 1.0).abs() < EPSILON);
        assert!((hermite(1.0, 1.0, 2.0, 5.0, 2.0) - 5.0).abs() < EPSILON);
    }

    #[test]
    fn hermite_linear_case() {
        // p0=0, m0=1, p1=1, m1=1 → straight line
        let v = hermite(0.5, 0.0, 1.0, 1.0, 1.0);
        assert!((v - 0.5).abs() < EPSILON, "v={v}");
    }

    #[test]
    fn hermite_deterministic() {
        let a = hermite(0.3, 0.0, 1.0, 1.0, 0.0);
        let b = hermite(0.3, 0.0, 1.0, 1.0, 0.0);
        assert_eq!(a, b);
    }

    #[test]
    fn hermite_3d_endpoints() {
        let p0 = (0.0_f32, 0.0, 0.0);
        let m0 = (1.0, 0.0, 0.0);
        let p1 = (1.0, 1.0, 0.0);
        let m1 = (1.0, 0.0, 0.0);
        let start = hermite_3d(0.0, p0, m0, p1, m1);
        assert!((start.0 - p0.0).abs() < EPSILON);
        assert!((start.1 - p0.1).abs() < EPSILON);
    }

    #[test]
    fn hermite_degenerate_zero_tangents_returns_endpoints() {
        // p0=p1, m0=m1=0 → flat line
        assert!((hermite(0.0, 1.0, 0.0, 1.0, 0.0) - 1.0).abs() < EPSILON);
        assert!((hermite(1.0, 1.0, 0.0, 1.0, 0.0) - 1.0).abs() < EPSILON);
        assert!((hermite(0.5, 1.0, 0.0, 1.0, 0.0) - 1.0).abs() < EPSILON);
    }
}
