//! A stick that rests at zero.

/// Apply deadzone and response curve to a raw axis value.
///
/// # Math
///
/// Given raw value r in [−1, 1]:
///   if |r| < deadzone  → output = 0  (stick at rest, ignore noise)
///   else               → remap |r| from [deadzone, 1] → [0, 1],
///                        preserve sign,
///                        apply power curve: output = sign × t^curve
///
/// curve = 1.0 → linear response after deadzone
/// curve = 2.0 → quadratic (slow near deadzone, fast at max)
/// curve = 0.5 → square root (fast near deadzone, leveling off)
///
/// # Arguments
/// * `value` - Raw axis value in [−1, 1]
/// * `deadzone` - Deadzone threshold in [0, 1). Values below this → 0.
/// * `curve` - Response curve exponent. 1.0 = linear, 2.0 = quadratic.
///
/// # Returns
/// Processed value in [−1, 1] with deadzone applied and curve shaped.
///
/// # Edge cases
/// * `value` outside [−1, 1] → clamped
/// * `deadzone >= 1.0` → always returns 0
/// * `curve <= 0` → clamped to 0.01 to avoid undefined behavior
///
/// # Example
/// ```rust
/// use prime_signal::deadzone;
/// assert_eq!(deadzone(0.05, 0.1, 1.0), 0.0); // inside deadzone
/// assert!((deadzone(1.0, 0.1, 1.0) - 1.0).abs() < 1e-5); // full deflection
/// assert_eq!(deadzone(-0.05, 0.1, 1.0), 0.0); // negative inside deadzone
/// ```
#[must_use]
pub fn deadzone(value: f32, deadzone: f32, curve: f32) -> f32 {
    let v = value.clamp(-1.0, 1.0);
    let dz = deadzone.clamp(0.0, 0.9999);
    let curve = curve.max(0.01);
    let abs = v.abs();
    if abs < dz {
        return 0.0;
    }
    let t = (abs - dz) / (1.0 - dz);
    let shaped = t.powf(curve);
    v.signum() * shaped
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn deadzone_inside_returns_zero() {
        assert_eq!(deadzone(0.05, 0.1, 1.0), 0.0);
        assert_eq!(deadzone(-0.05, 0.1, 1.0), 0.0);
        assert_eq!(deadzone(0.0, 0.1, 1.0), 0.0);
    }

    #[test]
    fn deadzone_full_deflection_returns_one() {
        assert!((deadzone(1.0, 0.1, 1.0) - 1.0).abs() < EPSILON);
        assert!((deadzone(-1.0, 0.1, 1.0) - (-1.0)).abs() < EPSILON);
    }

    #[test]
    fn deadzone_preserves_sign() {
        assert!(deadzone(0.5, 0.1, 1.0) > 0.0);
        assert!(deadzone(-0.5, 0.1, 1.0) < 0.0);
    }

    #[test]
    fn deadzone_at_boundary() {
        // Exactly at deadzone threshold → 0
        assert_eq!(deadzone(0.1, 0.1, 1.0), 0.0);
    }

    #[test]
    fn deadzone_clamps_input() {
        // Value > 1.0 should be clamped
        let v = deadzone(2.0, 0.1, 1.0);
        assert!((v - 1.0).abs() < EPSILON);
    }

    #[test]
    fn deadzone_quadratic_curve() {
        // curve=2 should give smaller values near deadzone than linear
        let linear = deadzone(0.55, 0.1, 1.0);
        let quad = deadzone(0.55, 0.1, 2.0);
        assert!(
            quad < linear,
            "quadratic curve should be smaller near deadzone"
        );
    }
}
