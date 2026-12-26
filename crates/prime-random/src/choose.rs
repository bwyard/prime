//! Picking from a list, and mixing one up.

use crate::{prng_range_f32, prng_range_usize};

/// Fisher-Yates shuffle. Returns new Vec, original unchanged. O(n).
/// ```rust
/// # use prime_random::prng_shuffled;
/// let v = vec![1, 2, 3, 4, 5];
/// let (s, _) = prng_shuffled(0, &v);
/// assert_eq!(s.len(), 5);
/// ```
#[must_use]
pub fn prng_shuffled<T: Clone>(seed: u32, slice: &[T]) -> (Vec<T>, u32) {
    (1..slice.len())
        .rev()
        .fold((slice.to_vec(), seed), |(mut out, s), i| {
            let (j, next) = prng_range_usize(s, i + 1);
            out.swap(i, j);
            (out, next)
        })
}

/// Random element from slice. `None` if empty.
/// ```rust
/// # use prime_random::prng_choose;
/// let (pick, _) = prng_choose(0, &["a", "b", "c"]);
/// assert!(pick.is_some());
/// ```
#[must_use]
pub fn prng_choose<T>(seed: u32, slice: &[T]) -> (Option<&T>, u32) {
    if slice.is_empty() {
        return (None, seed);
    }
    let (i, next) = prng_range_usize(seed, slice.len());
    (slice.get(i), next)
}

/// Weighted random choice — O(n) linear scan.
///
/// Sample `u ~ Uniform(0, sum(weights))`, return first index where cumulative sum >= u.
/// Empty weights returns 0; all-zero weights returns last index.
/// ```rust
/// # use prime_random::weighted_choice;
/// let (i, _s1) = weighted_choice(0, &[1.0, 2.0, 1.0]);
/// assert!(i < 3);
/// ```
#[must_use]
pub fn weighted_choice(seed: u32, weights: &[f32]) -> (usize, u32) {
    if weights.is_empty() {
        return (0, seed);
    }
    let total: f32 = weights.iter().sum();
    if total <= 0.0 {
        return (weights.len() - 1, seed);
    }
    let (u, s1) = prng_range_f32(seed, 0.0, total);
    let result = weights
        .iter()
        .enumerate()
        .try_fold(u, |remaining, (i, &w)| {
            let r = remaining - w;
            if r <= 0.0 { Err(i) } else { Ok(r) }
        });
    let idx = match result {
        Err(i) => i,
        Ok(_) => weights.len() - 1,
    };
    (idx, s1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weighted_choice_empty_returns_zero() {
        let (idx, _) = weighted_choice(0, &[]);
        assert_eq!(idx, 0);
    }

    #[test]
    fn weighted_choice_single_element() {
        (0..10u32).for_each(|i| {
            let (idx, _) = weighted_choice(i, &[1.0]);
            assert_eq!(idx, 0);
        });
    }

    #[test]
    fn weighted_choice_all_weight_on_one() {
        (0..20u32).for_each(|i| {
            let (idx, _) = weighted_choice(i, &[0.0, 0.0, 1.0, 0.0]);
            assert_eq!(idx, 2);
        });
    }

    #[test]
    fn weighted_choice_distribution_matches_weights() {
        let n = 10000usize;
        let counts = (0..n)
            .fold(([0usize; 3], 777u32), |(mut acc, s), _| {
                let (idx, next) = weighted_choice(s, &[1.0, 2.0, 1.0]);
                acc[idx] += 1;
                (acc, next)
            })
            .0;
        let tolerance = n / 20;
        assert!(counts[0].abs_diff(n / 4) < tolerance);
        assert!(counts[1].abs_diff(n / 2) < tolerance);
        assert!(counts[2].abs_diff(n / 4) < tolerance);
    }

    #[test]
    fn prng_shuffled_preserves_length() {
        let v = vec![1, 2, 3, 4, 5];
        let (s, _) = prng_shuffled(0, &v);
        assert_eq!(s.len(), 5);
    }

    #[test]
    fn prng_shuffled_original_unchanged() {
        let v = vec![1, 2, 3, 4, 5];
        let _ = prng_shuffled(0, &v);
        assert_eq!(v, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn prng_shuffled_contains_same_elements() {
        let v = vec![10u32, 20, 30, 40, 50];
        let (s, _) = prng_shuffled(42, &v);
        let mut sorted_orig = v.clone();
        let mut sorted_shuffled = s.clone();
        sorted_orig.sort_unstable();
        sorted_shuffled.sort_unstable();
        assert_eq!(sorted_orig, sorted_shuffled);
    }

    #[test]
    fn prng_shuffled_deterministic() {
        let v = vec![1, 2, 3, 4, 5];
        let (a, _) = prng_shuffled(7, &v);
        let (b, _) = prng_shuffled(7, &v);
        assert_eq!(a, b);
    }

    #[test]
    fn prng_shuffled_empty_returns_empty() {
        let v: Vec<i32> = vec![];
        let (s, _) = prng_shuffled(0, &v);
        assert_eq!(s.len(), 0);
    }

    #[test]
    fn prng_choose_returns_element_in_slice() {
        let v = vec!["a", "b", "c"];
        let (pick, _) = prng_choose(0, &v);
        assert!(pick.is_some());
        assert!(v.contains(pick.unwrap()));
    }

    #[test]
    fn prng_choose_empty_returns_none() {
        let v: Vec<i32> = vec![];
        let (pick, _) = prng_choose(0, &v);
        assert!(pick.is_none());
    }

    #[test]
    fn prng_choose_deterministic() {
        let v = vec![10, 20, 30, 40];
        let (a, _) = prng_choose(99, &v);
        let (b, _) = prng_choose(99, &v);
        assert_eq!(a, b);
    }

    #[test]
    fn prng_choose_single_element_always_returns_it() {
        let v = vec![42];
        let (pick, _) = prng_choose(0, &v);
        assert_eq!(*pick.unwrap(), 42);
    }
}
