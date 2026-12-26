//! Curves through every point.

/// Uniform Catmull-Rom spline segment.
///
/// Interpolates between `p1` and `p2`, using `p0` and `p3` as phantom
/// neighbours to compute tangents. The curve passes through `p1` at `t=0`
/// and `p2` at `t=1`.
///
/// # Math
///
/// ```text
/// tangent at p1: m0 = (p2 - p0) / 2
/// tangent at p2: m1 = (p3 - p1) / 2
/// result = hermite(t, p1, m0, p2, m1)
///
/// Equivalently (matrix form):
/// result = 0.5 * ( 2p1
///                + (-p0 + p2) * t
///                + (2p0 - 5p1 + 4p2 - p3) * t²
///                + (-p0 + 3p1 - 3p2 + p3) * t³ )
/// ```
///
/// # Arguments
/// * `t`      — parameter in [0, 1]
/// * `p0..p3` — four consecutive control points; curve segment is p1→p2
///
/// # Returns
/// Interpolated value on the p1→p2 segment.
///
/// # Edge cases
/// * `t = 0` → `p1`
/// * `t = 1` → `p2`
///
/// # Example
/// ```rust
/// use prime_splines::catmull_rom;
/// let v = catmull_rom(0.5, 0.0, 1.0, 2.0, 3.0);
/// assert!((v - 1.5).abs() < 1e-5);
/// ```
#[must_use]
pub fn catmull_rom(t: f32, p0: f32, p1: f32, p2: f32, p3: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * (2.0 * p1
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

/// Catmull-Rom spline segment on `(x, y, z)` tuples.
///
/// # Example
/// ```rust
/// use prime_splines::catmull_rom_3d;
/// let p = catmull_rom_3d(0.0, (0.0,0.0,0.0), (1.0,0.0,0.0), (2.0,0.0,0.0), (3.0,0.0,0.0));
/// assert!((p.0 - 1.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn catmull_rom_3d(
    t: f32,
    p0: (f32, f32, f32),
    p1: (f32, f32, f32),
    p2: (f32, f32, f32),
    p3: (f32, f32, f32),
) -> (f32, f32, f32) {
    (
        catmull_rom(t, p0.0, p1.0, p2.0, p3.0),
        catmull_rom(t, p0.1, p1.1, p2.1, p3.1),
        catmull_rom(t, p0.2, p1.2, p2.2, p3.2),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn catmull_rom_passes_through_inner_points() {
        // t=0 → p1, t=1 → p2
        assert!((catmull_rom(0.0, 0.0, 1.0, 2.0, 3.0) - 1.0).abs() < EPSILON);
        assert!((catmull_rom(1.0, 0.0, 1.0, 2.0, 3.0) - 2.0).abs() < EPSILON);
    }

    #[test]
    fn catmull_rom_midpoint_collinear() {
        // Uniform spacing: p0=0, p1=1, p2=2, p3=3 → linear
        let v = catmull_rom(0.5, 0.0, 1.0, 2.0, 3.0);
        assert!((v - 1.5).abs() < EPSILON, "v={v}");
    }

    #[test]
    fn catmull_rom_deterministic() {
        let a = catmull_rom(0.4, 0.0, 1.0, 0.5, 0.0);
        let b = catmull_rom(0.4, 0.0, 1.0, 0.5, 0.0);
        assert_eq!(a, b);
    }

    #[test]
    fn catmull_rom_3d_passes_through_p1() {
        let p = catmull_rom_3d(
            0.0,
            (0.0, 0.0, 0.0),
            (1.0, 2.0, 3.0),
            (3.0, 1.0, 0.0),
            (5.0, 0.0, 0.0),
        );
        assert!((p.0 - 1.0).abs() < EPSILON);
        assert!((p.1 - 2.0).abs() < EPSILON);
    }

    #[test]
    fn catmull_rom_degenerate_returns_constant() {
        assert!((catmull_rom(0.5, 5.0, 5.0, 5.0, 5.0) - 5.0).abs() < EPSILON);
    }

    #[test]
    fn catmull_rom_extrapolates_below_t0() {
        assert!(catmull_rom(-0.5, 0.0, 1.0, 2.0, 3.0).is_finite());
    }
}
