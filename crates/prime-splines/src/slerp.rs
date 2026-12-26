//! Turning from one rotation to another.

/// Spherical linear interpolation between two unit quaternions.
///
/// Takes the shorter arc (negates `q1` if `dot < 0`). Falls back to linear
/// interpolation when the quaternions are nearly identical (avoids division
/// by near-zero `sin(θ)`).
///
/// # Math
///
/// ```text
/// dot = q0·q1
/// if dot < 0: q1 = -q1, dot = -dot   ← shorter arc
/// if dot > 0.9995: lerp and normalise ← near-identical quaternions
///
/// θ = acos(dot)
/// result = sin((1-t)·θ)/sin(θ) · q0 + sin(t·θ)/sin(θ) · q1
/// ```
///
/// # Arguments
/// * `t`  — parameter in [0, 1]
/// * `q0` — start quaternion `(x, y, z, w)`, assumed unit length
/// * `q1` — end quaternion `(x, y, z, w)`, assumed unit length
///
/// # Returns
/// Unit quaternion interpolated along the shorter arc.
///
/// # Edge cases
/// * `t = 0` → `q0`
/// * `t = 1` → `q1` (or `-q1` if the shorter arc required negation)
/// * Nearly identical quaternions → normalised linear interpolation
///
/// # Example
/// ```rust
/// use prime_splines::slerp;
/// let q = slerp(0.0, (0.0, 0.0, 0.0, 1.0), (0.0, 0.0, 1.0, 0.0));
/// let (x, y, z, w) = q;
/// assert!((x*x + y*y + z*z + w*w - 1.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn slerp(t: f32, q0: (f32, f32, f32, f32), q1: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    let dot_raw = q0.0 * q1.0 + q0.1 * q1.1 + q0.2 * q1.2 + q0.3 * q1.3;

    // Shorter arc: negate q1 if dot is negative
    let (q1, dot) = if dot_raw < 0.0 {
        ((-q1.0, -q1.1, -q1.2, -q1.3), -dot_raw)
    } else {
        (q1, dot_raw)
    };

    // Near-identical quaternions → normalised linear interpolation
    if dot > 0.9995 {
        let rx = q0.0 + t * (q1.0 - q0.0);
        let ry = q0.1 + t * (q1.1 - q0.1);
        let rz = q0.2 + t * (q1.2 - q0.2);
        let rw = q0.3 + t * (q1.3 - q0.3);
        let len = (rx * rx + ry * ry + rz * rz + rw * rw).sqrt();
        return (rx / len, ry / len, rz / len, rw / len);
    }

    let theta = dot.acos();
    let sin_theta = theta.sin();
    let w0 = ((1.0 - t) * theta).sin() / sin_theta;
    let w1 = (t * theta).sin() / sin_theta;

    (
        w0 * q0.0 + w1 * q1.0,
        w0 * q0.1 + w1 * q1.1,
        w0 * q0.2 + w1 * q1.2,
        w0 * q0.3 + w1 * q1.3,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn slerp_t0_returns_q0() {
        let q0 = (0.0, 0.0, 0.0, 1.0_f32);
        let q1 = (0.0, 0.0, 1.0, 0.0_f32);
        let r = slerp(0.0, q0, q1);
        assert!((r.0 - q0.0).abs() < EPSILON);
        assert!((r.3 - q0.3).abs() < EPSILON);
    }

    #[test]
    fn slerp_t1_returns_q1() {
        let q0 = (0.0, 0.0, 0.0, 1.0_f32);
        let q1 = (0.0, 0.0, 1.0, 0.0_f32);
        let r = slerp(1.0, q0, q1);
        assert!((r.2 - q1.2).abs() < EPSILON);
        assert!((r.3 - q1.3).abs() < EPSILON);
    }

    #[test]
    fn slerp_preserves_unit_length() {
        let q0 = (0.0, 0.0, 0.0, 1.0_f32);
        let q1 = (0.0, 1.0, 0.0, 0.0_f32);
        for i in 0..=10 {
            let t = i as f32 / 10.0;
            let r = slerp(t, q0, q1);
            let len_sq = r.0 * r.0 + r.1 * r.1 + r.2 * r.2 + r.3 * r.3;
            assert!((len_sq - 1.0).abs() < 1e-3, "t={t} len_sq={len_sq}");
        }
    }

    #[test]
    fn slerp_deterministic() {
        let q0 = (0.0_f32, 0.0, 0.0, 1.0);
        let q1 = (0.0_f32, 0.0, 1.0, 0.0);
        let a = slerp(0.5, q0, q1);
        let b = slerp(0.5, q0, q1);
        assert_eq!(a, b);
    }

    #[test]
    fn slerp_halfway_is_equidistant() {
        // Identity → 90° rotation: midpoint should be a 45° rotation
        let q0 = (0.0_f32, 0.0, 0.0, 1.0); // identity
        let q1 = (0.0_f32, 0.0, 1.0, 0.0); // 180° around z
        let mid = slerp(0.5, q0, q1);
        // Should be 90° around z: (0, 0, sin(45°), cos(45°))
        let expected_w = std::f32::consts::FRAC_1_SQRT_2;
        assert!((mid.3.abs() - expected_w).abs() < 1e-3, "w={}", mid.3);
    }
}
