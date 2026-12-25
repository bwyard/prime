# prime-diffusion

Stochastic diffusion processes — Ornstein-Uhlenbeck and Geometric Brownian Motion, with seeded and unseeded variants.

Part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

- `ou_step` / `ou_step_seeded` — Ornstein-Uhlenbeck mean-reverting process
- `gbm_step` / `gbm_step_seeded` — Geometric Brownian Motion

## Usage

```rust
use prime_diffusion::{gbm_step_seeded, ou_step_seeded};

let dt = 0.01;

// Ornstein-Uhlenbeck — mean-reverting random walk (useful for AI behavior, price simulation)
let (mean, pull, noise) = (0.0, 0.5, 0.1);
let (position, seed) = ou_step_seeded(1.0, mean, pull, noise, dt, 42);

// Geometric Brownian Motion — multiplicative random walk (asset prices, population growth)
let (drift, volatility) = (0.05, 0.2);
let (price, seed) = gbm_step_seeded(100.0, drift, volatility, dt, seed);
assert!(price > 0.0);
```

## Design

Seeded variants use `prime-random` to thread noise deterministically. Unseeded variants accept a pre-sampled Wiener increment `w` for integration with external noise sources.

## License

MIT
