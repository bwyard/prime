//! The same with 64 bits.

/// SplitMix64 pure step — 64-bit PRNG with period 2^64.
///
/// For applications needing longer sequences than Mulberry32's 2^32 period.
/// An idle game at 100 draws/frame × 60fps exhausts Mulberry32 in ~8 days.
/// SplitMix64 lasts ~97 billion years at the same rate.
///
/// Same thesis contract: `(seed) -> (value, nextSeed)`.
/// ```rust
/// # use prime_random::prng_next_64;
/// let (v, s1) = prng_next_64(42u64);
/// assert!(v >= 0.0 && v < 1.0);
/// ```
#[must_use]
pub fn prng_next_64(seed: u64) -> (f64, u64) {
    let z0 = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let z1 = (z0 ^ (z0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let z2 = (z1 ^ (z1 >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    let z3 = z2 ^ (z2 >> 31);
    ((z3 as f64 / u64::MAX as f64).min(1.0_f64.next_down()), z0)
}

/// 64-bit float in [min, max).
/// ```rust
/// # use prime_random::prng_range_f64;
/// let (v, _) = prng_range_f64(42u64, 10.0, 20.0);
/// assert!(v >= 10.0 && v < 20.0);
/// ```
#[must_use]
pub fn prng_range_f64(seed: u64, min: f64, max: f64) -> (f64, u64) {
    if min >= max {
        return (min, seed);
    }
    let (v, next) = prng_next_64(seed);
    ((min + v * (max - min)).min(max.next_down()), next)
}

/// 64-bit Gaussian via Box-Muller. Higher precision than f32 variant.
/// ```rust
/// # use prime_random::prng_gaussian_64;
/// let (z, _) = prng_gaussian_64(42u64);
/// assert!(z.is_finite());
/// ```
#[must_use]
pub fn prng_gaussian_64(seed: u64) -> (f64, u64) {
    let (u1, s1) = prng_next_64(seed);
    let (u2, s2) = prng_next_64(s1);
    let u1_safe = if u1 < f64::EPSILON { f64::EPSILON } else { u1 };
    let z = (-2.0 * u1_safe.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
    (z, s2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prng_next;

    #[test]
    fn prng_next_64_in_range() {
        (0..1000u64).for_each(|i| {
            let (v, _) = prng_next_64(i);
            assert!((0.0..1.0).contains(&v), "prng_next_64({i}) = {v}");
        });
    }

    #[test]
    fn prng_next_64_deterministic() {
        let (a, sa) = prng_next_64(42);
        let (b, sb) = prng_next_64(42);
        assert_eq!(a.to_bits(), b.to_bits());
        assert_eq!(sa, sb);
    }

    #[test]
    fn prng_next_64_different_from_32() {
        let (v32, _) = prng_next(42);
        let (v64, _) = prng_next_64(42);
        // Different algorithms, different values (both valid)
        assert_ne!(f64::from(v32), v64);
    }

    #[test]
    fn prng_gaussian_64_finite() {
        (0..1000u64).for_each(|i| {
            let (g, _) = prng_gaussian_64(i);
            assert!(g.is_finite(), "prng_gaussian_64({i}) = {g}");
        });
    }
}
