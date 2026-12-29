//! Straight lines between two values, and ranges that repeat.

/// Linear interpolation between `a` and `b`.
///
/// # Math
///   lerp(a, b, t) = a + t × (b − a) = a × (1−t) + b × t
///
/// # Arguments
/// * `a` - Start value (returned when t = 0.0)
/// * `b` - End value (returned when t = 1.0)
/// * `t` - Interpolation factor. Not clamped — extrapolates outside \[0,1\].
///
/// # Example
/// ```rust
/// use prime_interp::lerp;
/// assert!((lerp(0.0, 10.0, 0.5) - 5.0).abs() < 1e-5);
/// assert!((lerp(0.0, 10.0, 0.0) - 0.0).abs() < 1e-5);
/// assert!((lerp(0.0, 10.0, 1.0) - 10.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + t * (b - a)
}

/// Lerp with t clamped to [0, 1].
/// ```rust
/// # use prime_interp::lerp_clamped;
/// assert!((lerp_clamped(0.0, 10.0, 1.5) - 10.0).abs() < 1e-5);
/// ```
#[must_use]
pub fn lerp_clamped(a: f32, b: f32, t: f32) -> f32 {
    lerp(a, b, t.clamp(0.0, 1.0))
}

/// Inverse lerp — the t that produces `v` between `a` and `b`.
///
/// # Math
///   inv_lerp(a, b, v) = (v − a) / (b − a)
///
/// # Arguments
/// * `a` - Start of range
/// * `b` - End of range. Must not equal `a`.
/// * `v` - Value to find t for
///
/// # Returns
/// t such that lerp(a, b, t) = v. Not clamped.
///
/// # Edge cases
/// * `a == b` → returns 0.0 (undefined, avoid)
///
/// # Example
/// ```rust
/// use prime_interp::inv_lerp;
/// assert!((inv_lerp(0.0, 10.0, 5.0) - 0.5).abs() < 1e-5);
/// ```
#[must_use]
pub fn inv_lerp(a: f32, b: f32, v: f32) -> f32 {
    if (b - a).abs() < f32::EPSILON {
        return 0.0;
    }
    (v - a) / (b - a)
}

/// Remap a value from one range to another.
///
/// # Math
///   remap(v, in_min, in_max, out_min, out_max) =
///     lerp(out_min, out_max, inv_lerp(in_min, in_max, v))
///
/// # Example
/// ```rust
/// use prime_interp::remap;
/// // Map 5 from [0,10] → [0,100]
/// assert!((remap(5.0, 0.0, 10.0, 0.0, 100.0) - 50.0).abs() < 1e-3);
/// ```
#[must_use]
pub fn remap(v: f32, in_min: f32, in_max: f32, out_min: f32, out_max: f32) -> f32 {
    lerp(out_min, out_max, inv_lerp(in_min, in_max, v))
}

/// One step from `value` toward `target` in a straight line, at most `max_step` far.
///
/// It never goes past the target, and the last step ends exactly on it. A filter such as a low-pass only comes nearer.
/// For a fade that takes so many seconds, step by the whole way × dt / seconds.
///
/// Every step is rounded, and over very many that adds up. At 48 kHz a fade between 0 and 1, or from 440 to 880, ends
/// within 0.5% of its time up to 10 seconds. In 2 minutes it can be off by 20%. For those, count the time and use
/// [`lerp`].
///
/// # Math
///   y = target,  if |target − value| ≤ max_step
///   y = value + sign(target − value) × max_step,  otherwise
///
/// # Arguments
/// * `value` - Where it is now
/// * `target` - Where it goes. It may be another one at every call.
/// * `max_step` - The most it moves in this call, up or down
///
/// # Returns
/// The next value. Pass it back in as `value`.
///
/// # Edge cases
/// * `max_step <= 0` or NaN → stays at `value`
/// * `max_step` too small to change `value` as an `f32` (from about `value` / 17 million down) → may never arrive
///
/// # Example
/// ```rust
/// use prime_interp::step_toward;
/// assert_eq!(step_toward(0.0, 1.0, 0.75), 0.75);
/// assert_eq!(step_toward(0.75, 1.0, 0.75), 1.0);
/// assert_eq!(step_toward(1.0, 0.0, 0.25), 0.75);
/// ```
#[must_use]
pub fn step_toward(value: f32, target: f32, max_step: f32) -> f32 {
    let step = max_step.max(0.0);
    let way = target - value;
    if way.abs() <= step {
        target
    } else {
        value + step.copysign(way)
    }
}

/// Repeat: wraps t into [0, length).
///
/// `repeat(2.5, 1.0) = 0.5`
/// ```rust
/// # use prime_interp::repeat;
/// assert!((repeat(2.5, 1.0) - 0.5).abs() < 1e-5);
/// assert!((repeat(-0.3, 1.0) - 0.7).abs() < 1e-5);
/// ```
#[must_use]
pub fn repeat(t: f32, length: f32) -> f32 {
    if length == 0.0 {
        return 0.0;
    }
    t - (t / length).floor() * length
}

/// Ping-pong: t bounces between 0 and length.
///
/// `pingpong(2.5, 1.0) = 0.5` — t=2.5 wraps to 0.5 on the return stroke.
/// ```rust
/// # use prime_interp::pingpong;
/// assert!((pingpong(2.5, 1.0) - 0.5).abs() < 1e-5);
/// assert!((pingpong(1.5, 1.0) - 0.5).abs() < 1e-5);
/// ```
#[must_use]
pub fn pingpong(t: f32, length: f32) -> f32 {
    if length == 0.0 {
        return 0.0;
    }
    let t = repeat(t, length * 2.0);
    length - (t - length).abs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn lerp_at_t0() {
        assert!((lerp(3.0, 7.0, 0.0) - 3.0).abs() < EPSILON);
    }

    #[test]
    fn lerp_at_t1() {
        assert!((lerp(3.0, 7.0, 1.0) - 7.0).abs() < EPSILON);
    }

    #[test]
    fn lerp_at_midpoint() {
        assert!((lerp(0.0, 10.0, 0.5) - 5.0).abs() < EPSILON);
    }

    #[test]
    fn lerp_extrapolates_below() {
        assert!((lerp(0.0, 10.0, -0.5) - (-5.0)).abs() < EPSILON);
    }

    #[test]
    fn lerp_extrapolates_above() {
        assert!((lerp(0.0, 10.0, 1.5) - 15.0).abs() < EPSILON);
    }

    #[test]
    fn inv_lerp_at_start() {
        assert!((inv_lerp(0.0, 10.0, 0.0) - 0.0).abs() < EPSILON);
    }

    #[test]
    fn inv_lerp_at_end() {
        assert!((inv_lerp(0.0, 10.0, 10.0) - 1.0).abs() < EPSILON);
    }

    #[test]
    fn inv_lerp_at_midpoint() {
        assert!((inv_lerp(0.0, 10.0, 5.0) - 0.5).abs() < EPSILON);
    }

    #[test]
    fn inv_lerp_equal_range_returns_zero() {
        assert_eq!(inv_lerp(5.0, 5.0, 5.0), 0.0);
    }

    #[test]
    fn remap_mid_value() {
        assert!((remap(5.0, 0.0, 10.0, 0.0, 100.0) - 50.0).abs() < EPSILON);
    }

    #[test]
    fn remap_start_value() {
        assert!((remap(0.0, 0.0, 10.0, -1.0, 1.0) - (-1.0)).abs() < EPSILON);
    }

    #[test]
    fn remap_end_value() {
        assert!((remap(10.0, 0.0, 10.0, -1.0, 1.0) - 1.0).abs() < EPSILON);
    }

    #[test]
    fn lerp_clamped_within_range() {
        assert!((lerp_clamped(0.0, 10.0, 0.5) - 5.0).abs() < EPSILON);
    }

    #[test]
    fn lerp_clamped_clamps_above() {
        assert!((lerp_clamped(0.0, 10.0, 1.5) - 10.0).abs() < EPSILON);
    }

    #[test]
    fn lerp_clamped_clamps_below() {
        assert!((lerp_clamped(0.0, 10.0, -0.5) - 0.0).abs() < EPSILON);
    }

    #[test]
    fn a_step_goes_up_and_down_by_no_more_than_it_may() {
        assert_eq!(step_toward(1.0, 5.0, 0.5), 1.5);
        assert_eq!(step_toward(1.0, -5.0, 0.5), 0.5);
    }

    #[test]
    fn the_last_step_ends_on_the_target() {
        assert_eq!(step_toward(0.9, 1.0, 0.5), 1.0);
        assert_eq!(step_toward(1.5, 1.0, 0.5), 1.0);
        assert_eq!(step_toward(1.0, 1.0, 0.0), 1.0);
        assert_eq!(step_toward(-3.0, 1.0, f32::INFINITY), 1.0);
    }

    #[test]
    fn a_step_that_is_no_step_stays() {
        assert_eq!(step_toward(1.0, 5.0, 0.0), 1.0);
        assert_eq!(step_toward(1.0, 5.0, -2.0), 1.0);
        assert_eq!(step_toward(1.0, 5.0, f32::NAN), 1.0);
    }

    #[test]
    fn repeat_wraps_positive() {
        assert!((repeat(2.5, 1.0) - 0.5).abs() < EPSILON);
    }

    #[test]
    fn repeat_wraps_negative() {
        assert!((repeat(-0.3, 1.0) - 0.7).abs() < EPSILON);
    }

    #[test]
    fn repeat_zero_length() {
        assert_eq!(repeat(5.0, 0.0), 0.0);
    }

    #[test]
    fn pingpong_bounces() {
        assert!((pingpong(0.5, 1.0) - 0.5).abs() < EPSILON);
        assert!((pingpong(1.5, 1.0) - 0.5).abs() < EPSILON);
        assert!((pingpong(2.5, 1.0) - 0.5).abs() < EPSILON);
    }

    #[test]
    fn pingpong_at_boundaries() {
        assert!((pingpong(0.0, 1.0)).abs() < EPSILON);
        assert!((pingpong(1.0, 1.0) - 1.0).abs() < EPSILON);
        assert!((pingpong(2.0, 1.0)).abs() < EPSILON);
    }
}
