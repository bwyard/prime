//! Points that fill a space evenly without a seed.

/// Van der Corput radical inverse — low-discrepancy sequence in `[0, 1)`.
///
/// Reflects the base-b digits of `n` around the decimal point:
/// `vdc(5, 2) = 0.101₂ = 5/8`.
/// ```rust
/// # use prime_random::van_der_corput;
/// assert!((van_der_corput(1, 2) - 0.5).abs() < 1e-10);
/// assert!((van_der_corput(2, 2) - 0.25).abs() < 1e-10);
/// ```
#[expect(
    clippy::cast_possible_truncation,
    reason = "rounds to the nearest `f32`"
)]
#[must_use]
pub fn van_der_corput(n: u32, base: u32) -> f32 {
    let mut result = 0.0_f64;
    let mut denom = 1_u64;
    let mut num = n;
    let b = u64::from(base);
    // ADVANCE-EXCEPTION: digit extraction terminates when num reaches 0
    while num > 0 {
        denom *= b;
        result += f64::from(num % base) / denom as f64;
        num /= base;
    }
    result as f32
}

/// 2D Halton sequence using bases 2 and 3. Returns `(x, y)` in `[0, 1)^2`.
/// ```rust
/// # use prime_random::halton_2d;
/// let (x, y) = halton_2d(1);
/// assert!((x - 0.5).abs() < 1e-5);
/// ```
#[must_use]
pub fn halton_2d(n: u32) -> (f32, f32) {
    (van_der_corput(n, 2), van_der_corput(n, 3))
}

/// 3D Halton sequence using bases 2, 3, and 5. Returns `(x, y, z)` in `[0, 1)^3`.
/// ```rust
/// # use prime_random::halton_3d;
/// let (x, y, z) = halton_3d(1);
/// assert!((x - 0.5).abs() < 1e-5);
/// assert!((z - 0.2).abs() < 1e-5);
/// ```
#[must_use]
pub fn halton_3d(n: u32) -> (f32, f32, f32) {
    (
        van_der_corput(n, 2),
        van_der_corput(n, 3),
        van_der_corput(n, 5),
    )
}

#[cfg(test)]
#[expect(clippy::cast_possible_truncation, reason = "small known numbers")]
mod tests {
    use super::*;
    use crate::draw::whole;
    use crate::prng_next;

    #[test]
    fn vdc_known_values_base_2() {
        assert!((van_der_corput(1, 2) - 0.5).abs() < 1e-6);
        assert!((van_der_corput(2, 2) - 0.25).abs() < 1e-6);
        assert!((van_der_corput(3, 2) - 0.75).abs() < 1e-6);
        assert!((van_der_corput(4, 2) - 0.125).abs() < 1e-6);
    }

    #[test]
    fn vdc_known_values_base_3() {
        assert!((van_der_corput(1, 3) - 1.0 / 3.0).abs() < 1e-6);
        assert!((van_der_corput(2, 3) - 2.0 / 3.0).abs() < 1e-6);
        assert!((van_der_corput(3, 3) - 1.0 / 9.0).abs() < 1e-6);
    }

    #[test]
    fn vdc_zero_returns_zero() {
        assert_eq!(van_der_corput(0, 2), 0.0);
        assert_eq!(van_der_corput(0, 3), 0.0);
    }

    #[test]
    fn halton_2d_known_values() {
        let (x, y) = halton_2d(1);
        assert!((x - 0.5).abs() < 1e-5);
        assert!((y - 1.0 / 3.0).abs() < 1e-5);
    }

    #[test]
    fn halton_2d_zero_is_origin() {
        let (x, y) = halton_2d(0);
        assert_eq!(x, 0.0);
        assert_eq!(y, 0.0);
    }

    #[test]
    fn halton_3d_known_values() {
        let (x, y, z) = halton_3d(1);
        assert!((x - 0.5).abs() < 1e-5);
        assert!((y - 1.0 / 3.0).abs() < 1e-5);
        assert!((z - 0.2).abs() < 1e-5);
    }

    #[test]
    fn halton_lower_discrepancy_than_prng() {
        // Halton should fill [0,1)^2 more uniformly than pseudo-random
        let n = 256usize;
        let bins = 4usize; // 4x4 grid = 16 cells
        // Halton
        let halton_counts = (0..n).fold([0usize; 16], |mut acc, i| {
            let (x, y) = halton_2d(i as u32);
            let bx = whole(x * bins as f32).min(bins - 1);
            let by = whole(y * bins as f32).min(bins - 1);
            acc[by * bins + bx] += 1;
            acc
        });
        // PRNG
        let prng_counts = (0..n)
            .fold(([0usize; 16], 42u32), |(mut acc, s), _| {
                let (x, s1) = prng_next(s);
                let (y, s2) = prng_next(s1);
                let bx = whole(x * bins as f32).min(bins - 1);
                let by = whole(y * bins as f32).min(bins - 1);
                acc[by * bins + bx] += 1;
                (acc, s2)
            })
            .0;
        let expected = n as f32 / 16.0;
        let halton_chi: f32 = halton_counts
            .iter()
            .map(|&c| (c as f32 - expected).powi(2) / expected)
            .sum();
        let prng_chi: f32 = prng_counts
            .iter()
            .map(|&c| (c as f32 - expected).powi(2) / expected)
            .sum();
        assert!(
            halton_chi < prng_chi,
            "Halton chi={halton_chi} should be < PRNG chi={prng_chi}"
        );
    }
}
