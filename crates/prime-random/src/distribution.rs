//! Numbers that are not spread evenly.

use crate::prng_next;
use std::f32::consts::PI;

/// Standard normal sample N(0,1) via Box-Muller. Consumes 2 draws.
///
/// `z = sqrt(-2 ln(u1)) * cos(2π u2)`. Clamps u1 away from 0.
/// ```rust
/// # use prime_random::prng_gaussian;
/// let (z, _) = prng_gaussian(42);
/// assert!(z.is_finite());
/// ```
#[must_use]
pub fn prng_gaussian(seed: u32) -> (f32, u32) {
    let (u1, s1) = prng_next(seed);
    let (u2, s2) = prng_next(s1);
    let u1_safe = if u1 < f32::EPSILON { f32::EPSILON } else { u1 };
    let z = (-2.0 * u1_safe.ln()).sqrt() * (2.0 * PI * u2).cos();
    (z, s2)
}

/// Full Box-Muller pair: `(z0, z1, next_seed)` where both are N(0,1).
/// ```rust
/// # use prime_random::prng_gaussian_pair;
/// let (z0, z1, _) = prng_gaussian_pair(42);
/// assert!(z0.is_finite() && z1.is_finite());
/// ```
#[must_use]
pub fn prng_gaussian_pair(seed: u32) -> (f32, f32, u32) {
    let (u1, s1) = prng_next(seed);
    let (u2, s2) = prng_next(s1);
    let u1_safe = if u1 < f32::EPSILON { f32::EPSILON } else { u1 };
    let r = (-2.0 * u1_safe.ln()).sqrt();
    let theta = 2.0 * PI * u2;
    (r * theta.cos(), r * theta.sin(), s2)
}

/// Exponential sample: `x = -ln(1-u)/λ`. Returns 0 when `lambda <= 0`.
/// ```rust
/// # use prime_random::prng_exponential;
/// let (x, _) = prng_exponential(42, 1.0);
/// assert!(x > 0.0);
/// ```
#[must_use]
pub fn prng_exponential(seed: u32, lambda: f32) -> (f32, u32) {
    let (u, next) = prng_next(seed);
    if lambda <= 0.0 {
        return (0.0, next);
    }
    (-(1.0 - u).ln() / lambda, next)
}

/// Uniform random point inside a disk. No rejection sampling.
///
/// `dist = radius * sqrt(u2)` gives area-uniform distribution.
/// ```rust
/// # use prime_random::prng_disk_uniform;
/// let (x, y, s1) = prng_disk_uniform(42, 5.0);
/// assert!(x * x + y * y <= 25.0 + 1e-5);
/// ```
#[must_use]
pub fn prng_disk_uniform(seed: u32, radius: f32) -> (f32, f32, u32) {
    let (u1, s1) = prng_next(seed);
    let (u2, s2) = prng_next(s1);
    let angle = 2.0 * PI * u1;
    let dist = radius * u2.sqrt();
    (dist * angle.cos(), dist * angle.sin(), s2)
}

/// Uniform random point in annulus `[r_inner, r_outer]`. Area-uniform.
///
/// `dist = sqrt(r_inner^2 + u2 * (r_outer^2 - r_inner^2))`
/// ```rust
/// # use prime_random::prng_annulus_uniform;
/// let (x, y, s1) = prng_annulus_uniform(42, 3.0, 6.0);
/// let d = (x * x + y * y).sqrt();
/// assert!(d >= 3.0 - 1e-5 && d <= 6.0 + 1e-5);
/// ```
#[must_use]
pub fn prng_annulus_uniform(seed: u32, r_inner: f32, r_outer: f32) -> (f32, f32, u32) {
    let (u1, s1) = prng_next(seed);
    let (u2, s2) = prng_next(s1);
    let angle = 2.0 * PI * u1;
    let r_in2 = r_inner * r_inner;
    let r_out2 = r_outer * r_outer;
    let dist = (r_in2 + u2 * (r_out2 - r_in2)).sqrt();
    (dist * angle.cos(), dist * angle.sin(), s2)
}

#[cfg(test)]
#[expect(clippy::cast_possible_truncation, reason = "small known numbers")]
mod tests {
    use super::*;

    #[test]
    fn gaussian_deterministic() {
        let (a, sa) = prng_gaussian(42);
        let (b, sb) = prng_gaussian(42);
        assert_eq!(a.to_bits(), b.to_bits());
        assert_eq!(sa, sb);
    }

    #[test]
    fn gaussian_mean_and_stddev() {
        let n = 10000usize;
        let (sum, sum_sq, _) = (0..n).fold((0.0_f32, 0.0_f32, 1u32), |(acc, sq, s), _| {
            let (g, next) = prng_gaussian(s);
            (acc + g, sq + g * g, next)
        });
        let mean = sum / n as f32;
        let variance = sum_sq / n as f32 - mean * mean;
        assert!(mean.abs() < 0.05, "mean={mean}");
        assert!(
            (variance.sqrt() - 1.0).abs() < 0.1,
            "stddev={}",
            variance.sqrt()
        );
    }

    #[test]
    fn gaussian_finite_for_many_seeds() {
        (0..1000u32).for_each(|i| {
            let (g, _) = prng_gaussian(i);
            assert!(g.is_finite(), "prng_gaussian({i}) = {g}");
        });
    }

    #[test]
    fn gaussian_pair_deterministic() {
        let (a0, a1, sa) = prng_gaussian_pair(42);
        let (b0, b1, sb) = prng_gaussian_pair(42);
        assert_eq!(a0.to_bits(), b0.to_bits());
        assert_eq!(a1.to_bits(), b1.to_bits());
        assert_eq!(sa, sb);
    }

    #[test]
    fn exponential_always_positive() {
        (0..1000u32).for_each(|i| {
            let (x, _) = prng_exponential(i, 1.0);
            assert!(x > 0.0, "prng_exponential({i}) = {x}");
        });
    }

    #[test]
    fn exponential_mean_matches_lambda() {
        let lambda = 2.0_f32;
        let n = 10000usize;
        let (sum, _) = (0..n).fold((0.0_f32, 1u32), |(acc, s), _| {
            let (x, next) = prng_exponential(s, lambda);
            (acc + x, next)
        });
        let mean = sum / n as f32;
        assert!(
            (mean - 1.0 / lambda).abs() < 0.05,
            "mean={mean}, expected={}",
            1.0 / lambda
        );
    }

    #[test]
    fn exponential_deterministic() {
        let (a, sa) = prng_exponential(42, 3.0);
        let (b, sb) = prng_exponential(42, 3.0);
        assert_eq!(a.to_bits(), b.to_bits());
        assert_eq!(sa, sb);
    }

    #[test]
    fn disk_uniform_within_radius() {
        let radius = 5.0_f32;
        (0..1000u32).for_each(|i| {
            let (x, y, _) = prng_disk_uniform(i, radius);
            let d = (x * x + y * y).sqrt();
            assert!(d <= radius + 1e-5, "seed {i}: dist={d} > radius={radius}");
        });
    }

    #[test]
    fn disk_uniform_deterministic() {
        let (x1, y1, s1) = prng_disk_uniform(42, 10.0);
        let (x2, y2, s2) = prng_disk_uniform(42, 10.0);
        assert_eq!(x1.to_bits(), x2.to_bits());
        assert_eq!(y1.to_bits(), y2.to_bits());
        assert_eq!(s1, s2);
    }

    #[test]
    fn annulus_uniform_within_bounds() {
        let r_inner = 3.0_f32;
        let r_outer = 7.0_f32;
        (0..1000u32).for_each(|i| {
            let (x, y, _) = prng_annulus_uniform(i, r_inner, r_outer);
            let d = (x * x + y * y).sqrt();
            assert!(
                d >= r_inner - 1e-5,
                "seed {i}: dist={d} < r_inner={r_inner}"
            );
            assert!(
                d <= r_outer + 1e-5,
                "seed {i}: dist={d} > r_outer={r_outer}"
            );
        });
    }

    #[test]
    fn annulus_uniform_deterministic() {
        let (x1, y1, s1) = prng_annulus_uniform(42, 2.0, 5.0);
        let (x2, y2, s2) = prng_annulus_uniform(42, 2.0, 5.0);
        assert_eq!(x1.to_bits(), x2.to_bits());
        assert_eq!(y1.to_bits(), y2.to_bits());
        assert_eq!(s1, s2);
    }

    #[test]
    fn gaussian_jarque_bera_normality() {
        let n = 10000usize;
        let (sum, sum2, sum3, sum4, _) = (0..n).fold(
            (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64, 1u32),
            |(s1, s2, s3, s4, seed), _| {
                let (g, next) = prng_gaussian(seed);
                let g = f64::from(g);
                (s1 + g, s2 + g * g, s3 + g * g * g, s4 + g * g * g * g, next)
            },
        );
        let mean = sum / n as f64;
        let m2 = sum2 / n as f64 - mean * mean;
        let m3 = sum3 / n as f64 - 3.0 * mean * sum2 / n as f64 + 2.0 * mean.powi(3);
        let m4 = sum4 / n as f64 - 4.0 * mean * sum3 / n as f64
            + 6.0 * mean.powi(2) * sum2 / n as f64
            - 3.0 * mean.powi(4);
        let skewness = m3 / m2.powf(1.5);
        let kurtosis = m4 / (m2 * m2) - 3.0; // excess kurtosis
        let jb = (n as f64 / 6.0) * (skewness.powi(2) + kurtosis.powi(2) / 4.0);
        // JB critical value at p=0.01 with 2 dof: 9.21
        assert!(
            jb < 9.21,
            "JB={jb}, skew={skewness}, kurt={kurtosis} — Gaussian fails normality"
        );
    }

    #[test]
    fn exponential_rate_chi_square() {
        let lambda = 2.0_f32;
        let n = 10000usize;
        let bins = 10usize;
        // Exponential CDF: F(x) = 1 - exp(-lambda*x)
        // Bin boundaries at F^{-1}(i/bins) = -ln(1 - i/bins) / lambda
        let boundaries: Vec<f32> = (1..bins)
            .map(|i| -(1.0 - i as f32 / bins as f32).ln() / lambda)
            .collect();
        let counts = (0..n)
            .fold(([0usize; 10], 1u32), |(mut acc, s), _| {
                let (x, next) = prng_exponential(s, lambda);
                let bin = boundaries.iter().position(|&b| x < b).unwrap_or(bins - 1);
                acc[bin] += 1;
                (acc, next)
            })
            .0;
        let expected = n as f32 / bins as f32;
        let chi_sq: f32 = counts
            .iter()
            .map(|&c| (c as f32 - expected).powi(2) / expected)
            .sum();
        assert!(
            chi_sq < 21.67,
            "chi_sq={chi_sq} — Exponential fails distribution test"
        );
    }

    #[test]
    fn disk_uniform_area_coverage() {
        // Points in inner half of disk (r < R/2) should be ~25% (area ratio)
        let n = 10000usize;
        let radius = 10.0_f32;
        let inner_count = (0..n)
            .fold((0usize, 1u32), |(count, s), _| {
                let (x, y, next) = prng_disk_uniform(s, radius);
                let r = (x * x + y * y).sqrt();
                (count + usize::from(r < radius / 2.0), next)
            })
            .0;
        let ratio = inner_count as f32 / n as f32;
        // Expected: (R/2)^2 / R^2 = 0.25, tolerance 3%
        assert!(
            (ratio - 0.25).abs() < 0.03,
            "inner ratio={ratio}, expected ~0.25"
        );
    }

    #[test]
    fn annulus_uniform_area_coverage() {
        // Points in inner half of annulus area should be ~50%
        let n = 10000usize;
        let r_inner = 3.0_f32;
        let r_outer = 7.0_f32;
        let r_mid_sq = (r_inner * r_inner + r_outer * r_outer) / 2.0;
        let r_mid = r_mid_sq.sqrt();
        let inner_count = (0..n)
            .fold((0usize, 1u32), |(count, s), _| {
                let (x, y, next) = prng_annulus_uniform(s, r_inner, r_outer);
                let r = (x * x + y * y).sqrt();
                (count + usize::from(r < r_mid), next)
            })
            .0;
        let ratio = inner_count as f32 / n as f32;
        assert!(
            (ratio - 0.5).abs() < 0.03,
            "inner ratio={ratio}, expected ~0.5"
        );
    }

    #[test]
    fn disk_uniform_multi_radius_coverage() {
        let n = 20000usize;
        let radius = 10.0_f32;
        // Test at r/4, r/2, 3r/4 — areas should be 6.25%, 25%, 56.25%
        let (q1, q2, q3, _) = (0..n).fold((0usize, 0usize, 0usize, 1u32), |(c1, c2, c3, s), _| {
            let (x, y, next) = prng_disk_uniform(s, radius);
            let r = (x * x + y * y).sqrt();
            (
                c1 + usize::from(r < radius * 0.25),
                c2 + usize::from(r < radius * 0.5),
                c3 + usize::from(r < radius * 0.75),
                next,
            )
        });
        let r1 = q1 as f32 / n as f32;
        let r2 = q2 as f32 / n as f32;
        let r3 = q3 as f32 / n as f32;
        assert!(
            (r1 - 0.0625).abs() < 0.02,
            "r/4 ratio={r1}, expected ~0.0625"
        );
        assert!((r2 - 0.25).abs() < 0.02, "r/2 ratio={r2}, expected ~0.25");
        assert!(
            (r3 - 0.5625).abs() < 0.02,
            "3r/4 ratio={r3}, expected ~0.5625"
        );
    }

    #[test]
    fn gaussian_anderson_darling() {
        let n = 1000usize;
        let mut samples: Vec<f32> = (0..n)
            .fold((vec![], 42u32), |(mut v, s), _| {
                let (g, next) = prng_gaussian(s);
                v.push(g);
                (v, next)
            })
            .0;
        samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
        // Phi (standard normal CDF) — Abramowitz & Stegun rational approximation
        let phi = |x: f32| -> f32 {
            let x = f64::from(x);
            let t = 1.0 / (1.0 + 0.231_641_9 * x.abs());
            let d = 0.398_942_280_401_432_7; // 1/sqrt(2*pi)
            let p = d * (-x * x / 2.0).exp();
            let poly = t
                * (0.319_381_530
                    + t * (-0.356_563_782
                        + t * (1.781_477_937 + t * (-1.821_255_978 + t * 1.330_274_429))));
            let result = if x >= 0.0 { 1.0 - p * poly } else { p * poly };
            result as f32
        };
        let a2: f32 = -(1..=n)
            .map(|i| {
                let p = phi(samples[i - 1]);
                let q = phi(samples[n - i]);
                let p = p.clamp(1e-10, 1.0 - 1e-10);
                let q = q.clamp(1e-10, 1.0 - 1e-10);
                (2 * i - 1) as f32 * (p.ln() + (1.0 - q).ln())
            })
            .sum::<f32>()
            / n as f32
            - n as f32;
        // Adjusted statistic
        let a2_star = a2 * (1.0 + 0.75 / n as f32 + 2.25 / (n * n) as f32);
        // Critical value at p=0.01: 1.035
        assert!(
            a2_star < 1.035,
            "A2*={a2_star} — Gaussian fails Anderson-Darling at p=0.01"
        );
    }
}
