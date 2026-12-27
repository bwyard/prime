//! Looking back into sound that is kept in a ring.

/// Reads a delay line at a time that can lie between two samples, for combs, choruses, plucked strings and echoes.
///
/// The caller owns the ring and writes each new sample over the oldest one. This only reads it.
///
/// A loop that reads first and then writes what it read is one sample longer than `delay`, because the newest sample is
/// still the one before. For a string that sounds at `freq`, read at `sample_rate / freq − 1`.
///
/// # Math
///
/// The cubic through the four samples around that time (third-order Lagrange). With `a` the newest of them and `t` the
/// way from `b` to `c`:
///   y = b + t × (c1 + t × (c2 + t × c3))
///   c1 = c − a/3 − b/2 − d/6,  c2 = (a + c)/2 − b,  c3 = (d − a)/6 + (b − c)/2
///
/// # Arguments
/// * `ring` - The last samples
/// * `newest` - Index of the newest one
/// * `delay` - How many samples to look back
///
/// # Edge cases
/// * `delay` is clamped to [1, length − 3], because the curve needs a sample on either side
/// * A ring of fewer than 4 samples gives 0
/// * `newest` beyond the end goes round
///
/// # Example
/// ```rust
/// // The newest sample is 5.0, and the one before it wraps round to the end.
/// let ring = [5.0, 0.0, 1.0, 2.0, 3.0, 4.0];
/// assert_eq!(prime_signal::delay_read(&ring, 0, 2.0), 3.0);
/// assert!((prime_signal::delay_read(&ring, 0, 1.25) - 3.75).abs() < 1e-6);
/// ```
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the delay is positive and at most the length of the ring"
)]
pub fn delay_read(ring: &[f32], newest: usize, delay: f32) -> f32 {
    let length = ring.len();
    if length < 4 {
        return 0.0;
    }
    let delay = delay.min((length - 3) as f32).max(1.0);
    let whole = delay as usize;
    let t = delay - whole as f32;
    let newest = if newest < length {
        newest
    } else {
        newest % length
    };
    let ago = |samples: usize| {
        // One comparison instead of a remainder, which is slow.
        let place = if samples <= newest {
            newest - samples
        } else {
            newest + length - samples
        };
        ring.get(place).copied().unwrap_or(0.0)
    };
    let [a, b, c, d] = [whole - 1, whole, whole + 1, whole + 2].map(ago);
    let first = c - a / 3.0 - b / 2.0 - d / 6.0;
    let second = f32::midpoint(a, c) - b;
    let third = (d - a) / 6.0 + (b - c) / 2.0;
    ((third * t + second) * t + first) * t + b
}
