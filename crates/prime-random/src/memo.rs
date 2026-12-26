//! A function as a table.

use crate::draw::whole;

/// Evaluate f(x) with memoization over a precomputed lookup table.
///
/// Builds a table of n evenly-spaced samples in [a, b], then interpolates.
/// Thesis-compatible: the table is computed once (LOAD+COMPUTE), then
/// lookups are O(1) with linear interpolation (pure COMPUTE).
///
/// # Returns
/// A closure that maps x -> f(x) approximately, with O(1) lookup cost.
///
/// # Panics
/// The closure panics if `n` is 0, because there is nothing to interpolate between.
///
/// # Example
/// ```rust
/// use prime_random::memoize_1d;
/// let fast_sin = memoize_1d(|x: f32| x.sin(), 0.0, std::f32::consts::PI, 1000);
/// assert!((fast_sin(1.0) - 1.0_f32.sin()).abs() < 0.01);
/// ```
#[expect(
    clippy::indexing_slicing,
    reason = "from `n = 1` up, `i` is at most `n - 1` and the table has `n + 1` entries"
)]
pub fn memoize_1d(f: fn(f32) -> f32, a: f32, b: f32, n: usize) -> impl Fn(f32) -> f32 {
    let table: Vec<f32> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            f(a + t * (b - a))
        })
        .collect();
    let step = (b - a) / n as f32;
    move |x: f32| {
        let t = (x - a) / step;
        let i = whole(t).min(n - 1);
        let frac = t - i as f32;
        table[i] * (1.0 - frac) + table[i + 1] * frac
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memoize_1d_approximates_sin() {
        let fast_sin = memoize_1d(f32::sin, 0.0, std::f32::consts::PI, 1000);
        // Check at several points
        for i in 0..100 {
            let x = i as f32 * std::f32::consts::PI / 100.0;
            assert!((fast_sin(x) - x.sin()).abs() < 0.01, "x={x}");
        }
    }

    #[test]
    fn memoize_1d_deterministic() {
        let f = memoize_1d(|x| x * x, 0.0, 10.0, 100);
        assert_eq!(f(5.0).to_bits(), f(5.0).to_bits());
    }
}
