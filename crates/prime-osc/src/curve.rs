//! Curves for fades and slides.

/// How far an exponential approach has come at `t`, scaled to arrive exactly at `t = 1`.
///
/// # Math
///   y = (1 − e^(−bend × t)) / (1 − e^(−bend))
///   bend = 0 → y = t
///
/// # Arguments
/// * `t` - Time as a share of the whole, clamped to [0, 1]
/// * `bend` - 0 is a straight line. At 7 half the way is done after a tenth of the time.
///   Below 0 counts as 0.
///
/// # Example
/// ```rust
/// assert_eq!(prime_osc::exp_curve(0.5, 0.0), 0.5);
/// assert!((prime_osc::exp_curve(0.1, 7.0) - 0.504).abs() < 1e-3);
/// ```
#[must_use]
pub fn exp_curve(t: f32, bend: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if bend > 0.0 {
        (-bend * t).exp_m1() / (-bend).exp_m1()
    } else {
        t
    }
}

/// Pitch on the way from one frequency to another, by equal intervals in equal times.
///
/// # Math
///   y = from × (to / from)^t
///
/// # Arguments
/// * `t` - Share of the way, clamped to [0, 1]
///
/// # Edge cases
/// * Frequencies below 0.001 count as 0.001, because no interval leads to 0
///
/// # Example
/// ```rust
/// assert!((prime_osc::glide(110.0, 440.0, 0.5) - 220.0).abs() < 1e-3);
/// ```
#[must_use]
pub fn glide(from: f32, to: f32, t: f32) -> f32 {
    let (from, to) = (from.max(1e-3), to.max(1e-3));
    from * (to / from).powf(t.clamp(0.0, 1.0))
}
