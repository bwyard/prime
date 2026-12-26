# prime-random

Seeded, deterministic randomness. Mulberry32 PRNG, probability distributions, geometric sampling, and quasi-random sequences. No hidden state — the seed is the RNG.

Part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

- `prng_next` / `prng_range_f32` / `prng_bool` — core Mulberry32 PRNG
- `prng_gaussian` / `prng_exponential` — probability distributions
- `prng_disk_uniform` / `prng_annulus_uniform` — geometric sampling
- `prng_shuffled` / `prng_choose` / `weighted_choice` — collection sampling
- `van_der_corput` / Halton sequences — quasi-random low-discrepancy
- `CausalStep<T>` — builder-style API for threaded state

## Usage

```rust
use prime_random::{prng_gaussian, prng_next, prng_shuffled};

// Thread state forward explicitly — same seed always produces the same sequence
let (value, seed) = prng_next(42);
let (next_value, seed) = prng_next(seed);
assert_ne!(value, next_value);

// Gaussian sample
let (sample, seed) = prng_gaussian(seed);

// Shuffle a slice without mutating it
let items = [1, 2, 3, 4, 5];
let (shuffled, seed) = prng_shuffled(seed, &items);
assert_eq!(shuffled.len(), items.len());
```

## Design

State is threaded explicitly: every function takes a seed and returns `(value, next_seed)`. No struct, no mutable write head, no global state. Deterministic across platforms.

## License

MIT
