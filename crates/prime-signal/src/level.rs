//! How loud a sound is, in decibels and as a factor.

/// The factor that makes a sound so many decibels louder, or softer below 0.
///
/// # Math
///   gain = 10^(db / 20)
///
/// This is for the height of a wave: 6 dB is about twice as high, 20 dB ten times. Decibels add up, so gains multiply.
///
/// # Edge cases
/// * `db = -∞` → 0, which is silence
///
/// # Example
/// ```rust
/// use prime_signal::db_to_gain;
/// assert_eq!(db_to_gain(0.0), 1.0);
/// assert!((db_to_gain(-6.0) - 0.5012).abs() < 1e-4);
/// assert!((db_to_gain(20.0) - 10.0).abs() < 1e-4);
/// ```
#[must_use]
pub fn db_to_gain(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}
