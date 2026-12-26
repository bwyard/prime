//! Integrals from random samples.

use crate::prng_next;

/// 1D Monte Carlo integration of `f` over `[a, b]`.
///
/// `estimate = (b - a) / n * Σ f(x_i)` where `x_i ~ Uniform(a, b)`.
/// ```rust
/// # use prime_random::monte_carlo_1d;
/// let (est, _s) = monte_carlo_1d(42, |x| x.sin(), 0.0, std::f32::consts::PI, 10000);
/// assert!((est - 2.0).abs() < 0.1);
/// ```
#[must_use]
pub fn monte_carlo_1d(seed: u32, f: fn(f32) -> f32, a: f32, b: f32, n: usize) -> (f32, u32) {
    let width = b - a;
    let (sum, final_seed) = (0..n).fold((0.0_f32, seed), |(acc, s), _| {
        let (u, next) = prng_next(s);
        (acc + f(a + u * width), next)
    });
    (width * sum / n as f32, final_seed)
}

/// 2D Monte Carlo integration over `[x0, x1] x [y0, y1]`.
///
/// `estimate = area / n * Σ f(x_i, y_i)`.
/// ```rust
/// # use prime_random::monte_carlo_2d;
/// let (est, _s) = monte_carlo_2d(42, |x, y| x * y, 0.0, 1.0, 0.0, 1.0, 10000);
/// assert!((est - 0.25).abs() < 0.05);
/// ```
#[must_use]
pub fn monte_carlo_2d(
    seed: u32,
    f: fn(f32, f32) -> f32,
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
    n: usize,
) -> (f32, u32) {
    let area = (x1 - x0) * (y1 - y0);
    let (sum, final_seed) = (0..n).fold((0.0_f32, seed), |(acc, s), _| {
        let (ux, s1) = prng_next(s);
        let (uy, s2) = prng_next(s1);
        (acc + f(x0 + ux * (x1 - x0), y0 + uy * (y1 - y0)), s2)
    });
    (area * sum / n as f32, final_seed)
}

/// 1D stratified Monte Carlo — divides [a, b] into n equal strata, samples one point per stratum.
///
/// Converges at O(1/n) for smooth functions vs O(1/√n) for plain MC.
/// ```rust
/// # use prime_random::monte_carlo_1d_stratified;
/// let (est, _s) = monte_carlo_1d_stratified(42, |x| x.sin(), 0.0, std::f32::consts::PI, 100);
/// assert!((est - 2.0).abs() < 0.01);
/// ```
#[must_use]
pub fn monte_carlo_1d_stratified(
    seed: u32,
    f: fn(f32) -> f32,
    a: f32,
    b: f32,
    n: usize,
) -> (f32, u32) {
    let width = b - a;
    let stratum = width / n as f32;
    let (sum, final_seed) = (0..n).fold((0.0_f32, seed), |(acc, s), i| {
        let (u, next) = prng_next(s);
        let x = a + (i as f32 + u) * stratum;
        (acc + f(x), next)
    });
    (width * sum / n as f32, final_seed)
}

/// 1D Monte Carlo with Welford's online variance estimate.
///
/// `estimate = mean(f(x_i)) * (b - a)`, variance via numerically stable running sum.
/// ```rust
/// # use prime_random::monte_carlo_1d_with_variance;
/// let (est, var, _s) = monte_carlo_1d_with_variance(42, |x| x.sin(), 0.0, std::f32::consts::PI, 10000);
/// assert!((est - 2.0).abs() < 0.1);
/// assert!(var > 0.0);
/// ```
#[must_use]
pub fn monte_carlo_1d_with_variance(
    seed: u32,
    f: fn(f32) -> f32,
    a: f32,
    b: f32,
    n: usize,
) -> (f32, f32, u32) {
    let width = b - a;
    let (mean, m2, _, final_seed) = (0..n).fold(
        (0.0_f32, 0.0_f32, 0_usize, seed),
        |(prev_mean, prev_m2, count, s), _| {
            let (u, next) = prng_next(s);
            let sample = f(a + u * width);
            let new_count = count + 1;
            let delta = sample - prev_mean;
            let new_mean = prev_mean + delta / new_count as f32;
            let delta2 = sample - new_mean;
            (new_mean, prev_m2 + delta * delta2, new_count, next)
        },
    );
    let variance = if n > 1 {
        m2 / (n - 1) as f32 * width * width
    } else {
        0.0
    };
    (mean * width, variance, final_seed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn mc_1d_sin_integral() {
        let (est, _) = monte_carlo_1d(42, f32::sin, 0.0, PI, 50000);
        assert!((est - 2.0).abs() < 0.05, "est={est}");
    }

    #[test]
    fn mc_1d_deterministic() {
        let a = monte_carlo_1d(42, f32::sin, 0.0, PI, 100);
        let b = monte_carlo_1d(42, f32::sin, 0.0, PI, 100);
        assert_eq!(a.0.to_bits(), b.0.to_bits());
        assert_eq!(a.1, b.1);
    }

    #[test]
    fn mc_1d_stratified_sin_integral() {
        // Stratified should be much more accurate than plain MC at same n
        let (est, _) = monte_carlo_1d_stratified(42, f32::sin, 0.0, PI, 100);
        assert!((est - 2.0).abs() < 0.01, "stratified est={est}");
    }

    #[test]
    fn mc_1d_stratified_beats_plain() {
        let n = 100;
        let (plain, _) = monte_carlo_1d(42, f32::sin, 0.0, PI, n);
        let (strat, _) = monte_carlo_1d_stratified(42, f32::sin, 0.0, PI, n);
        let plain_err = (plain - 2.0).abs();
        let strat_err = (strat - 2.0).abs();
        assert!(
            strat_err < plain_err,
            "stratified err={strat_err} should beat plain err={plain_err}"
        );
    }

    #[test]
    fn mc_1d_stratified_deterministic() {
        let a = monte_carlo_1d_stratified(42, f32::sin, 0.0, PI, 100);
        let b = monte_carlo_1d_stratified(42, f32::sin, 0.0, PI, 100);
        assert_eq!(a.0.to_bits(), b.0.to_bits());
        assert_eq!(a.1, b.1);
    }

    #[test]
    fn mc_2d_xy_integral() {
        let (est, _) = monte_carlo_2d(42, |x, y| x * y, 0.0, 1.0, 0.0, 1.0, 50000);
        assert!((est - 0.25).abs() < 0.02, "est={est}");
    }

    #[test]
    fn mc_2d_deterministic() {
        let a = monte_carlo_2d(42, |x, y| x * y, 0.0, 1.0, 0.0, 1.0, 100);
        let b = monte_carlo_2d(42, |x, y| x * y, 0.0, 1.0, 0.0, 1.0, 100);
        assert_eq!(a.0.to_bits(), b.0.to_bits());
        assert_eq!(a.1, b.1);
    }

    #[test]
    fn mc_1d_variance_positive() {
        let (est, var, _) = monte_carlo_1d_with_variance(42, f32::sin, 0.0, PI, 10000);
        assert!((est - 2.0).abs() < 0.1, "est={est}");
        assert!(var > 0.0, "variance should be positive, got {var}");
    }

    #[test]
    fn mc_1d_variance_zero_for_n1() {
        let (_, var, _) = monte_carlo_1d_with_variance(42, f32::sin, 0.0, PI, 1);
        assert_eq!(var, 0.0);
    }

    #[test]
    fn mc_1d_convergence_rate() {
        // Error should decrease as O(1/sqrt(n)). Compare error at n=100 vs n=10000.
        // Ratio of errors should be ~sqrt(100) = 10.
        let true_value = 2.0_f32; // integral of sin(x) over [0, pi]
        let (est_100, _) = monte_carlo_1d(42, f32::sin, 0.0, PI, 100);
        let (est_10k, _) = monte_carlo_1d(42, f32::sin, 0.0, PI, 10000);
        let err_100 = (est_100 - true_value).abs();
        let err_10k = (est_10k - true_value).abs();
        // 100x more samples should give ~10x less error
        // Allow wide tolerance since single-run MC is noisy
        assert!(err_10k < err_100, "10K should be more accurate than 100");
        let improvement = err_100 / err_10k;
        assert!(
            improvement > 3.0,
            "improvement ratio={improvement}, expected >3 for O(1/sqrt(n))"
        );
    }

    #[test]
    fn mc_stratified_convergence_rate_superiority() {
        // Stratified at n=100 should be as accurate as plain MC at n=1000+
        let true_value = 2.0_f32;
        let (strat_100, _) = monte_carlo_1d_stratified(42, f32::sin, 0.0, PI, 100);
        let (plain_1000, _) = monte_carlo_1d(42, f32::sin, 0.0, PI, 1000);
        let strat_err = (strat_100 - true_value).abs();
        let plain_err = (plain_1000 - true_value).abs();
        // Stratified at n=100 should beat or match plain at n=1000
        assert!(
            strat_err < plain_err * 2.0,
            "strat_100 err={strat_err}, plain_1000 err={plain_err}"
        );
    }
}
