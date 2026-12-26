//! Ways to get from 0 to 1.

use std::f32::consts::PI;

/// Quadratic ease-in. t² — accelerates from zero.
///
/// # Math
///   f(t) = t²
#[must_use]
pub fn ease_in_quad(t: f32) -> f32 {
    t * t
}

/// Quadratic ease-out. 1−(1−t)² — decelerates to zero.
///
/// # Math
///   f(t) = 1 − (1−t)² = t × (2−t)
#[must_use]
pub fn ease_out_quad(t: f32) -> f32 {
    t * (2.0 - t)
}

/// Quadratic ease-in-out. S-curve with quadratic segments.
///
/// # Math
///   t < 0.5 → 2t²
///   t ≥ 0.5 → 1 − (−2t+2)² / 2
#[must_use]
pub fn ease_in_out_quad(t: f32) -> f32 {
    if t < 0.5 {
        2.0 * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
    }
}

/// Cubic ease-in. t³
#[must_use]
pub fn ease_in_cubic(t: f32) -> f32 {
    t * t * t
}

/// Cubic ease-out. 1−(1−t)³
#[must_use]
pub fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

/// Cubic ease-in-out.
#[must_use]
pub fn ease_in_out_cubic(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Quartic ease-in. t⁴
#[must_use]
pub fn ease_in_quart(t: f32) -> f32 {
    t * t * t * t
}

/// Quartic ease-out. 1−(1−t)⁴
#[must_use]
pub fn ease_out_quart(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(4)
}

/// Quartic ease-in-out.
#[must_use]
pub fn ease_in_out_quart(t: f32) -> f32 {
    if t < 0.5 {
        8.0 * t * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(4) / 2.0
    }
}

/// Quintic ease-in. t⁵
#[must_use]
pub fn ease_in_quint(t: f32) -> f32 {
    t * t * t * t * t
}

/// Quintic ease-out. 1−(1−t)⁵
#[must_use]
pub fn ease_out_quint(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(5)
}

/// Quintic ease-in-out.
#[must_use]
pub fn ease_in_out_quint(t: f32) -> f32 {
    if t < 0.5 {
        16.0 * t * t * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(5) / 2.0
    }
}

/// Sine ease-in.
///
/// # Math
///   f(t) = 1 − cos(t × π/2)
#[must_use]
pub fn ease_in_sine(t: f32) -> f32 {
    1.0 - (t * PI / 2.0).cos()
}

/// Sine ease-out.
///
/// # Math
///   f(t) = sin(t × π/2)
#[must_use]
pub fn ease_out_sine(t: f32) -> f32 {
    (t * PI / 2.0).sin()
}

/// Sine ease-in-out.
///
/// # Math
///   f(t) = −(cos(πt) − 1) / 2
#[must_use]
pub fn ease_in_out_sine(t: f32) -> f32 {
    -((PI * t).cos() - 1.0) / 2.0
}

/// Exponential ease-in.
///
/// # Math
///   t = 0 → 0.0
///   t > 0 → 2^(10t − 10)
#[must_use]
pub fn ease_in_expo(t: f32) -> f32 {
    if t == 0.0 {
        0.0
    } else {
        (2.0_f32).powf(10.0 * t - 10.0)
    }
}

/// Exponential ease-out.
///
/// # Math
///   t = 1 → 1.0
///   t < 1 → 1 − 2^(−10t)
#[expect(clippy::float_cmp, reason = "only the very end is special")]
#[must_use]
pub fn ease_out_expo(t: f32) -> f32 {
    if t == 1.0 {
        1.0
    } else {
        1.0 - (2.0_f32).powf(-10.0 * t)
    }
}

/// Exponential ease-in-out.
#[expect(clippy::float_cmp, reason = "only the very end is special")]
#[must_use]
pub fn ease_in_out_expo(t: f32) -> f32 {
    if t == 0.0 {
        return 0.0;
    }
    if t == 1.0 {
        return 1.0;
    }
    if t < 0.5 {
        (2.0_f32).powf(20.0 * t - 10.0) / 2.0
    } else {
        (2.0 - (2.0_f32).powf(-20.0 * t + 10.0)) / 2.0
    }
}

/// Circular ease-in. Based on quarter circle arc.
///
/// # Math
///   f(t) = 1 − √(1 − t²)
#[must_use]
pub fn ease_in_circ(t: f32) -> f32 {
    1.0 - (1.0 - t * t).sqrt()
}

/// Circular ease-out.
///
/// # Math
///   f(t) = √(1 − (t−1)²)
#[must_use]
pub fn ease_out_circ(t: f32) -> f32 {
    (1.0 - (t - 1.0).powi(2)).sqrt()
}

/// Circular ease-in-out.
#[must_use]
pub fn ease_in_out_circ(t: f32) -> f32 {
    if t < 0.5 {
        (1.0 - (1.0 - (2.0 * t).powi(2)).sqrt()) / 2.0
    } else {
        ((1.0 - (-2.0 * t + 2.0).powi(2)).sqrt() + 1.0) / 2.0
    }
}

/// Elastic ease-in — spring past zero then snap to target.
///
/// # Math
///   c4 = 2π / 3
///   t = 0 → 0; t = 1 → 1
///   else → −2^(10t−10) × sin((10t−10.75) × c4)
///
/// # Returns
/// May return values outside [0, 1] — the elastic overshoot is intentional.
#[expect(clippy::float_cmp, reason = "only the very end is special")]
#[must_use]
pub fn ease_in_elastic(t: f32) -> f32 {
    if t == 0.0 {
        return 0.0;
    }
    if t == 1.0 {
        return 1.0;
    }
    let c4 = 2.0 * PI / 3.0;
    -(2.0_f32).powf(10.0 * t - 10.0) * ((10.0 * t - 10.75) * c4).sin()
}

/// Elastic ease-out — overshoot then settle.
///
/// # Math
///   c4 = 2π / 3
///   t = 0 → 0; t = 1 → 1
///   else → 2^(−10t) × sin((10t−0.75) × c4) + 1
#[expect(clippy::float_cmp, reason = "only the very end is special")]
#[must_use]
pub fn ease_out_elastic(t: f32) -> f32 {
    if t == 0.0 {
        return 0.0;
    }
    if t == 1.0 {
        return 1.0;
    }
    let c4 = 2.0 * PI / 3.0;
    (2.0_f32).powf(-10.0 * t) * ((10.0 * t - 0.75) * c4).sin() + 1.0
}

/// Elastic ease-in-out.
#[expect(clippy::float_cmp, reason = "only the very end is special")]
#[must_use]
pub fn ease_in_out_elastic(t: f32) -> f32 {
    if t == 0.0 {
        return 0.0;
    }
    if t == 1.0 {
        return 1.0;
    }
    let c5 = 2.0 * PI / 4.5;
    if t < 0.5 {
        -(2.0_f32).powf(20.0 * t - 10.0) * ((20.0 * t - 11.125) * c5).sin() / 2.0
    } else {
        (2.0_f32).powf(-20.0 * t + 10.0) * ((20.0 * t - 11.125) * c5).sin() / 2.0 + 1.0
    }
}

/// Bounce ease-out — bounces at the end, settling to target.
///
/// # Math
///
/// Piecewise polynomial approximating a bouncing ball:
///   n1 = 7.5625, d1 = 2.75
///   if t < 1/d1:             n1 × t²
///   elif t < 2/d1:   t -= 1.5/d1;  n1×t² + 0.75
///   elif t < 2.5/d1: t -= 2.25/d1; n1×t² + 0.9375
///   else:            t -= 2.625/d1; n1×t² + 0.984375
#[must_use]
pub fn ease_out_bounce(t: f32) -> f32 {
    let n1 = 7.5625_f32;
    let d1 = 2.75_f32;
    let mut t = t;
    if t < 1.0 / d1 {
        n1 * t * t
    } else if t < 2.0 / d1 {
        t -= 1.5 / d1;
        n1 * t * t + 0.75
    } else if t < 2.5 / d1 {
        t -= 2.25 / d1;
        n1 * t * t + 0.9375
    } else {
        t -= 2.625 / d1;
        n1 * t * t + 0.984_375
    }
}

/// Bounce ease-in — bounces at the start.
///
/// # Math
///   f(t) = 1 − ease_out_bounce(1 − t)
#[must_use]
pub fn ease_in_bounce(t: f32) -> f32 {
    1.0 - ease_out_bounce(1.0 - t)
}

/// Bounce ease-in-out.
#[must_use]
pub fn ease_in_out_bounce(t: f32) -> f32 {
    if t < 0.5 {
        (1.0 - ease_out_bounce(1.0 - 2.0 * t)) / 2.0
    } else {
        (1.0 + ease_out_bounce(2.0 * t - 1.0)) / 2.0
    }
}

/// Ease in with overshoot (back). `s = 1.70158`.
/// ```rust
/// # use prime_interp::ease_in_back;
/// assert!((ease_in_back(0.0)).abs() < 1e-5);
/// assert!((ease_in_back(1.0) - 1.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn ease_in_back(t: f32) -> f32 {
    let s = 1.70158_f32;
    t * t * ((s + 1.0) * t - s)
}

/// Ease out with overshoot (back). `s = 1.70158`.
/// ```rust
/// # use prime_interp::ease_out_back;
/// assert!((ease_out_back(0.0)).abs() < 1e-5);
/// assert!((ease_out_back(1.0) - 1.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn ease_out_back(t: f32) -> f32 {
    let s = 1.70158_f32;
    let t = t - 1.0;
    t * t * ((s + 1.0) * t + s) + 1.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    fn check_ease(f: &dyn Fn(f32) -> f32, name: &str) {
        assert!(
            (f(0.0) - 0.0).abs() < 0.01,
            "{name}(0) should be ~0, got {}",
            f(0.0)
        );
        assert!(
            (f(1.0) - 1.0).abs() < 0.01,
            "{name}(1) should be ~1, got {}",
            f(1.0)
        );
    }

    #[test]
    fn all_ease_in_functions_boundary() {
        check_ease(&ease_in_quad, "ease_in_quad");
        check_ease(&ease_in_cubic, "ease_in_cubic");
        check_ease(&ease_in_quart, "ease_in_quart");
        check_ease(&ease_in_quint, "ease_in_quint");
        check_ease(&ease_in_sine, "ease_in_sine");
        check_ease(&ease_in_expo, "ease_in_expo");
        check_ease(&ease_in_circ, "ease_in_circ");
        check_ease(&ease_in_elastic, "ease_in_elastic");
        check_ease(&ease_in_bounce, "ease_in_bounce");
        check_ease(&ease_in_back, "ease_in_back");
    }

    #[test]
    fn all_ease_out_functions_boundary() {
        check_ease(&ease_out_quad, "ease_out_quad");
        check_ease(&ease_out_cubic, "ease_out_cubic");
        check_ease(&ease_out_quart, "ease_out_quart");
        check_ease(&ease_out_quint, "ease_out_quint");
        check_ease(&ease_out_sine, "ease_out_sine");
        check_ease(&ease_out_expo, "ease_out_expo");
        check_ease(&ease_out_circ, "ease_out_circ");
        check_ease(&ease_out_elastic, "ease_out_elastic");
        check_ease(&ease_out_bounce, "ease_out_bounce");
        check_ease(&ease_out_back, "ease_out_back");
    }

    #[test]
    fn all_ease_in_out_functions_boundary() {
        check_ease(&ease_in_out_quad, "ease_in_out_quad");
        check_ease(&ease_in_out_cubic, "ease_in_out_cubic");
        check_ease(&ease_in_out_quart, "ease_in_out_quart");
        check_ease(&ease_in_out_quint, "ease_in_out_quint");
        check_ease(&ease_in_out_sine, "ease_in_out_sine");
        check_ease(&ease_in_out_expo, "ease_in_out_expo");
        check_ease(&ease_in_out_circ, "ease_in_out_circ");
        check_ease(&ease_in_out_elastic, "ease_in_out_elastic");
        check_ease(&ease_in_out_bounce, "ease_in_out_bounce");
    }

    #[test]
    fn ease_in_cubic_is_monotone() {
        let mut prev = 0.0f32;
        for i in 1..=100 {
            let t = i as f32 / 100.0;
            let v = ease_in_cubic(t);
            assert!(v >= prev - EPSILON, "ease_in_cubic not monotone at t={t}");
            prev = v;
        }
    }

    #[test]
    fn ease_out_cubic_is_monotone() {
        let mut prev = 0.0f32;
        for i in 1..=100 {
            let t = i as f32 / 100.0;
            let v = ease_out_cubic(t);
            assert!(v >= prev - EPSILON, "ease_out_cubic not monotone at t={t}");
            prev = v;
        }
    }

    #[test]
    fn ease_out_bounce_bounded() {
        for i in 0..=100 {
            let t = i as f32 / 100.0;
            let v = ease_out_bounce(t);
            assert!(
                (-0.01..=1.01).contains(&v),
                "ease_out_bounce({t}) = {v} out of bounds"
            );
        }
    }

    #[test]
    fn ease_in_back_boundaries() {
        assert!((ease_in_back(0.0)).abs() < EPSILON);
        assert!((ease_in_back(1.0) - 1.0).abs() < EPSILON);
    }

    #[test]
    fn ease_in_back_undershoots() {
        // Back easing goes negative before t=0.5
        assert!(ease_in_back(0.2) < 0.0);
    }

    #[test]
    fn ease_out_back_boundaries() {
        assert!((ease_out_back(0.0)).abs() < EPSILON);
        assert!((ease_out_back(1.0) - 1.0).abs() < EPSILON);
    }

    #[test]
    fn ease_out_back_overshoots() {
        // Back easing overshoots past 1.0 before settling
        assert!(ease_out_back(0.8) > 1.0);
    }
}
