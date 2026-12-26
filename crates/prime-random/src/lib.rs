//! prime-random — Seeded deterministic randomness.
//!
//! All public functions are LOAD + COMPUTE. No STORE. No JUMP. No exceptions.
//!
//! Thesis: the seed IS the thread. Who holds the seed controls who can
//! advance it. Consent revocation = stop threading the seed forward.
//! No DELETE needed — the sequence is causally inert without its key.
//!
//! # Receiver Model
//!
//! Each function is a **receiver** (context function) that extracts typed
//! information from the same causal datum (a u32 seed). The same seed
//! produces different valid outputs depending on which receiver reads it:
//!
//! | Receiver | Output | Interpretation |
//! |----------|--------|----------------|
//! | `prng_next` | `f32` | Uniform probability in [0, 1) |
//! | `prng_bool` | `bool` | Bernoulli trial with threshold p |
//! | `prng_gaussian` | `f32` | Standard normal N(0, 1) |
//! | `prng_exponential` | `f32` | Waiting time with rate λ |
//! | `prng_disk_uniform` | `(f32, f32)` | Spatial coordinate in disk |
//! | `prng_annulus_uniform` | `(f32, f32)` | Spatial coordinate in annulus |
//! | `prng_choose` | `&T` | Element selection from collection |
//! | `weighted_choice` | `usize` | Weighted element index |
//!
//! This is the thesis **Context primitive**: `I(data, receiver)` not `I(data)`.
//! Information is relational — a property of the relationship between the
//! causal datum and the function that reads it.

#![forbid(unsafe_code)]

mod causal;
mod choose;
mod distribution;
mod draw;
mod draw_64;
mod memo;
mod monte_carlo;
mod poisson;
mod quasi;

pub use causal::{CausalStep, prng_gaussian_causal, prng_next_causal};
pub use choose::{prng_choose, prng_shuffled, weighted_choice};
pub use distribution::{
    prng_annulus_uniform, prng_disk_uniform, prng_exponential, prng_gaussian, prng_gaussian_pair,
};
pub use draw::{prng_bool, prng_next, prng_next_with_entropy, prng_range_f32, prng_range_usize};
pub use draw_64::{prng_gaussian_64, prng_next_64, prng_range_f64};
pub use memo::memoize_1d;
pub use monte_carlo::{
    monte_carlo_1d, monte_carlo_1d_stratified, monte_carlo_1d_with_variance, monte_carlo_2d,
};
pub use poisson::poisson_disk_2d;
pub use quasi::{halton_2d, halton_3d, van_der_corput};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
