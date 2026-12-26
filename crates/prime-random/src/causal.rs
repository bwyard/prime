//! Draws that keep the seed they came from.

use crate::{prng_gaussian, prng_next};

/// A value with its causal parent recorded.
///
/// Enables backward traversal of deterministic sequences. The `parent_seed`
/// records which seed produced this value, allowing replay verification
/// without storing the full history.
///
/// # Thesis
/// The fold pattern preserves causal sequence but doesn't record ancestry.
/// `CausalStep` makes the parent explicit — you can always answer
/// "what input produced this output?" without replaying from genesis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CausalStep<T> {
    /// The computed value at this step.
    pub value: T,
    /// The seed that was the causal parent of this value.
    pub parent_seed: u32,
    /// The next seed (causal successor).
    pub next_seed: u32,
}

/// `prng_next` with causal ancestry recorded.
/// ```rust
/// # use prime_random::{prng_next_causal, CausalStep};
/// let step = prng_next_causal(42);
/// assert_eq!(step.parent_seed, 42);
/// assert!(step.value >= 0.0 && step.value < 1.0);
/// ```
#[must_use]
pub fn prng_next_causal(seed: u32) -> CausalStep<f32> {
    let (value, next_seed) = prng_next(seed);
    CausalStep {
        value,
        parent_seed: seed,
        next_seed,
    }
}

/// `prng_gaussian` with causal ancestry recorded.
/// ```rust
/// # use prime_random::{prng_gaussian_causal, CausalStep};
/// let step = prng_gaussian_causal(42);
/// assert!(step.value.is_finite());
/// assert_eq!(step.parent_seed, 42);
/// ```
#[must_use]
pub fn prng_gaussian_causal(seed: u32) -> CausalStep<f32> {
    let (value, next_seed) = prng_gaussian(seed);
    CausalStep {
        value,
        parent_seed: seed,
        next_seed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn causal_step_records_parent() {
        let step = prng_next_causal(42);
        assert_eq!(step.parent_seed, 42);
        let (v, _) = prng_next(42);
        assert_eq!(step.value.to_bits(), v.to_bits());
    }

    #[test]
    fn causal_step_chain_is_traceable() {
        let s0 = prng_next_causal(42);
        let s1 = prng_next_causal(s0.next_seed);
        let s2 = prng_next_causal(s1.next_seed);
        // Chain: 42 -> s0.next_seed -> s1.next_seed -> s2.next_seed
        assert_eq!(s1.parent_seed, s0.next_seed);
        assert_eq!(s2.parent_seed, s1.next_seed);
    }

    #[test]
    fn causal_gaussian_records_parent() {
        let step = prng_gaussian_causal(42);
        assert_eq!(step.parent_seed, 42);
        let (v, _) = prng_gaussian(42);
        assert_eq!(step.value.to_bits(), v.to_bits());
    }

    #[test]
    fn causal_step_in_fold() {
        // Build a causal log via fold
        let history: Vec<CausalStep<f32>> = (0..10)
            .fold((vec![], 42u32), |(mut log, seed), _| {
                let step = prng_next_causal(seed);
                let next = step.next_seed;
                log.push(step);
                (log, next)
            })
            .0;
        // Every step's parent is the previous step's next_seed
        (1..history.len()).for_each(|i| {
            assert_eq!(history[i].parent_seed, history[i - 1].next_seed);
        });
    }
}
