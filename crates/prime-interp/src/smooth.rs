//! A soft start and end.

/// Hermite smoothstep — S-curve from 0 to 1.
///
/// # Math
///   t = clamp((x − e0) / (e1 − e0), 0, 1)
///   return t² × (3 − 2t)
///
/// Zero first derivative at both endpoints.
///
/// # Arguments
/// * `edge0` - Lower edge (returns 0 below this)
/// * `edge1` - Upper edge (returns 1 above this)
/// * `x` - Input value
///
/// # Edge cases
/// * `x <= edge0` → 0.0
/// * `x >= edge1` → 1.0
///
/// # Example
/// ```rust
/// use prime_interp::smoothstep;
/// assert!((smoothstep(0.0, 1.0, 0.5) - 0.5).abs() < 1e-5);
/// assert!((smoothstep(0.0, 1.0, 0.0) - 0.0).abs() < 1e-5);
/// assert!((smoothstep(0.0, 1.0, 1.0) - 1.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Ken Perlin's smootherstep — C2 continuity (zero 1st AND 2nd derivative at edges).
///
/// # Math
///   t = clamp((x − e0) / (e1 − e0), 0, 1)
///   return t³ × (t × (6t − 15) + 10)
///
/// Smoother than smoothstep at the cost of slightly more computation.
/// Preferred for noise functions and terrain blending.
///
/// # Example
/// ```rust
/// use prime_interp::smootherstep;
/// assert!((smootherstep(0.0, 1.0, 0.5) - 0.5).abs() < 1e-5);
/// assert!((smootherstep(0.0, 1.0, 0.0) - 0.0).abs() < 1e-5);
/// assert!((smootherstep(0.0, 1.0, 1.0) - 1.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn smootherstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * t * (t * (6.0 * t - 15.0) + 10.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn smoothstep_at_edge0() {
        assert!((smoothstep(0.0, 1.0, 0.0) - 0.0).abs() < EPSILON);
    }

    #[test]
    fn smoothstep_at_edge1() {
        assert!((smoothstep(0.0, 1.0, 1.0) - 1.0).abs() < EPSILON);
    }

    #[test]
    fn smoothstep_at_midpoint() {
        assert!((smoothstep(0.0, 1.0, 0.5) - 0.5).abs() < EPSILON);
    }

    #[test]
    fn smoothstep_clamped_below() {
        assert!((smoothstep(0.0, 1.0, -1.0) - 0.0).abs() < EPSILON);
    }

    #[test]
    fn smoothstep_clamped_above() {
        assert!((smoothstep(0.0, 1.0, 2.0) - 1.0).abs() < EPSILON);
    }

    #[test]
    fn smootherstep_at_edge0() {
        assert!((smootherstep(0.0, 1.0, 0.0) - 0.0).abs() < EPSILON);
    }

    #[test]
    fn smootherstep_at_edge1() {
        assert!((smootherstep(0.0, 1.0, 1.0) - 1.0).abs() < EPSILON);
    }

    #[test]
    fn smootherstep_at_midpoint() {
        assert!((smootherstep(0.0, 1.0, 0.5) - 0.5).abs() < EPSILON);
    }
}
