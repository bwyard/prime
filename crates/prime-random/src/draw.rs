//! One number from a seed, and the seed after it.

/// The whole part of a number. Anything below zero counts as zero.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "only the whole part is asked for, and it saturates at both ends"
)]
#[inline]
pub(crate) fn whole(x: f32) -> usize {
    x as usize
}

/// Mulberry32 pure step. `(seed) → (value in [0,1), next_seed)`.
///
/// Cross-language parity: identical algorithm in TypeScript.
///
/// # Example
/// ```rust
/// use prime_random::prng_next;
/// let (v, s1) = prng_next(42);
/// assert!(v >= 0.0 && v < 1.0);
/// ```
#[expect(
    clippy::cast_possible_truncation,
    reason = "rounds to the nearest `f32`"
)]
#[must_use]
pub fn prng_next(seed: u32) -> (f32, u32) {
    let z0 = seed.wrapping_add(0x6D2B_79F5);
    let z1 = (z0 ^ (z0 >> 15)).wrapping_mul(z0 | 1);
    let z2 = z1 ^ z1.wrapping_add((z1 ^ (z1 >> 7)).wrapping_mul(z1 | 0x3D));
    let value = f64::from(z2 ^ (z2 >> 14)) / 4_294_967_296.0;
    // The largest draws round up to 1.0 as f32.
    ((value as f32).min(1.0_f32.next_down()), z0)
}

/// Float in `[min, max)`. Returns `(min, seed)` when `min >= max`.
/// ```rust
/// # use prime_random::prng_range_f32;
/// let (v, _) = prng_range_f32(0, 2.0, 5.0);
/// assert!(v >= 2.0 && v < 5.0);
/// ```
#[must_use]
pub fn prng_range_f32(seed: u32, min: f32, max: f32) -> (f32, u32) {
    if min >= max {
        return (min, seed);
    }
    let (v, next) = prng_next(seed);
    ((min + v * (max - min)).min(max.next_down()), next)
}

/// Integer in `[0, n)`. Returns 0 when `n` is 0.
/// ```rust
/// # use prime_random::prng_range_usize;
/// let (i, _) = prng_range_usize(0, 10);
/// assert!(i < 10);
/// ```
#[must_use]
pub fn prng_range_usize(seed: u32, n: usize) -> (usize, u32) {
    let (v, next) = prng_next(seed);
    (whole(v * n as f32).min(n.saturating_sub(1)), next)
}

/// Bool with probability `p` of true. Clamps `p` to `[0, 1]`.
/// ```rust
/// # use prime_random::prng_bool;
/// let (b, _) = prng_bool(0, 1.0);
/// assert!(b);
/// ```
#[must_use]
pub fn prng_bool(seed: u32, p: f32) -> (bool, u32) {
    let (v, next) = prng_next(seed);
    (v < p.clamp(0.0, 1.0), next)
}

/// PRNG step with external entropy XOR'd into next_seed. `entropy = 0` is identical to [`prng_next`].
/// ```rust
/// # use prime_random::prng_next_with_entropy;
/// let (v, _) = prng_next_with_entropy(42, 0xDEAD_BEEF);
/// assert!(v >= 0.0 && v < 1.0);
/// ```
#[must_use]
pub fn prng_next_with_entropy(seed: u32, entropy: u32) -> (f32, u32) {
    let (value, next) = prng_next(seed);
    (value, next ^ entropy)
}

#[cfg(test)]
#[expect(clippy::cast_possible_truncation, reason = "small known numbers")]
mod tests {
    use super::*;

    #[test]
    fn prng_next_in_range() {
        (0..1000u32).for_each(|i| {
            let (v, _) = prng_next(i);
            assert!((0.0..1.0).contains(&v), "prng_next({i}) = {v} out of [0,1)");
        });
    }

    #[test]
    fn prng_next_same_seed_same_value() {
        let (a, _) = prng_next(42);
        let (b, _) = prng_next(42);
        assert_eq!(a.to_bits(), b.to_bits());
    }

    #[test]
    fn prng_next_threads_deterministically() {
        let seq_a: Vec<f32> = (0..10)
            .fold((vec![], 99u32), |(mut v, s), _| {
                let (val, next) = prng_next(s);
                v.push(val);
                (v, next)
            })
            .0;
        let seq_b: Vec<f32> = (0..10)
            .fold((vec![], 99u32), |(mut v, s), _| {
                let (val, next) = prng_next(s);
                v.push(val);
                (v, next)
            })
            .0;
        assert_eq!(seq_a, seq_b);
    }

    #[test]
    fn entropy_zero_same_as_prng_next() {
        let (v1, s1) = prng_next(42);
        let (v2, s2) = prng_next_with_entropy(42, 0);
        assert_eq!(v1.to_bits(), v2.to_bits());
        assert_eq!(s1, s2);
    }

    #[test]
    fn entropy_changes_next_seed() {
        let (_, s1) = prng_next_with_entropy(42, 0xDEAD_BEEF);
        let (_, s2) = prng_next_with_entropy(42, 0);
        assert_ne!(s1, s2);
    }

    #[test]
    fn prng_next_chi_square_uniform() {
        // Divide [0,1) into 10 bins. 10K samples should distribute ~1000 per bin.
        let n = 10000usize;
        let bins = 10usize;
        let counts = (0..n)
            .fold(([0usize; 10], 1u32), |(mut acc, s), _| {
                let (v, next) = prng_next(s);
                let bin = whole(v * bins as f32).min(bins - 1);
                acc[bin] += 1;
                (acc, next)
            })
            .0;
        let expected = n as f32 / bins as f32;
        let chi_sq: f32 = counts
            .iter()
            .map(|&c| (c as f32 - expected).powi(2) / expected)
            .sum();
        // Chi-square with 9 dof: critical value at p=0.01 is 21.67
        assert!(
            chi_sq < 21.67,
            "chi_sq={chi_sq} — PRNG fails uniformity test"
        );
    }

    #[test]
    fn prng_next_ks_uniform() {
        // Max deviation from CDF of uniform should be small
        let n = 1000usize;
        let mut samples: Vec<f32> = (0..n)
            .fold((vec![], 42u32), |(mut v, s), _| {
                let (val, next) = prng_next(s);
                v.push(val);
                (v, next)
            })
            .0;
        samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let max_dev = samples
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let empirical = (i + 1) as f32 / n as f32;
                (v - empirical).abs()
            })
            .fold(0.0_f32, f32::max);
        // KS critical value at p=0.01 for n=1000: ~0.0408
        assert!(
            max_dev < 0.05,
            "KS max deviation={max_dev} — PRNG fails uniformity"
        );
    }

    #[test]
    fn prng_next_serial_correlation() {
        // Pearson correlation between consecutive values should be near 0
        let n = 10000usize;
        let (values, _) = (0..n).fold((vec![], 42u32), |(mut v, s), _| {
            let (val, next) = prng_next(s);
            v.push(val);
            (v, next)
        });
        let mean: f32 = values.iter().sum::<f32>() / n as f32;
        let var: f32 = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / n as f32;
        let cov: f32 = values
            .windows(2)
            .map(|w| (w[0] - mean) * (w[1] - mean))
            .sum::<f32>()
            / (n - 1) as f32;
        let correlation = cov / var;
        assert!(
            correlation.abs() < 0.03,
            "serial correlation={correlation}, expected near 0"
        );
    }

    #[test]
    fn prng_next_runs_test() {
        // Count runs above/below median. Should be ~n/2 ± sqrt(n).
        let n = 10000usize;
        let (values, _) = (0..n).fold((vec![], 42u32), |(mut v, s), _| {
            let (val, next) = prng_next(s);
            v.push(val);
            (v, next)
        });
        let median = 0.5_f32; // theoretical median of Uniform(0,1)
        let above: Vec<bool> = values.iter().map(|&v| v > median).collect();
        let runs = 1 + above.windows(2).filter(|w| w[0] != w[1]).count();
        let n1 = above.iter().filter(|&&b| b).count() as f32;
        let n2 = above.iter().filter(|&&b| !b).count() as f32;
        let expected_runs = 1.0 + 2.0 * n1 * n2 / (n1 + n2);
        let std_runs = ((2.0 * n1 * n2 * (2.0 * n1 * n2 - n1 - n2))
            / ((n1 + n2).powi(2) * (n1 + n2 - 1.0)))
            .sqrt();
        let z = (runs as f32 - expected_runs) / std_runs;
        // z should be in [-2.58, 2.58] at 99% confidence
        assert!(z.abs() < 2.58, "runs z-score={z}, expected |z|<2.58");
    }

    #[test]
    fn prng_next_multi_seed_uniformity() {
        // First output from 10000 different seeds should be uniformly distributed
        let n = 10000usize;
        let bins = 10usize;
        let counts = (0..n as u32).fold([0usize; 10], |mut acc, seed| {
            let (v, _) = prng_next(seed);
            let bin = whole(v * bins as f32).min(bins - 1);
            acc[bin] += 1;
            acc
        });
        let expected = n as f32 / bins as f32;
        let chi_sq: f32 = counts
            .iter()
            .map(|&c| (c as f32 - expected).powi(2) / expected)
            .sum();
        assert!(
            chi_sq < 21.67,
            "multi-seed chi_sq={chi_sq} — first values not uniform across seeds"
        );
    }
}
