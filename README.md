# PRIME

Pure math foundation for the FORM/SCORE/STAGE ecosystem. No game concepts, no audio, no graphics pipeline — just math expressed as pure functions.

```text
PRIME   pure math foundation  ← this library
SCORE   audio framework       → imports prime-osc, prime-interp, prime-signal, prime-random
FORM    graphics framework    → imports prime-sdf, prime-noise, prime-color, prime-spatial
STAGE   game systems          → imports PRIME + FORM + SCORE
```

## Thesis

PRIME is built on four primitives that underlie all computation:

- **Time** — computation unfolds as a sequence of discrete steps
- **Causality** — each step depends only on the previous step's output
- **Information** — state is created (appended), never destroyed
- **Context** — every function receives its full context as parameters

These map to four operations that every PRIME function follows:

- **LOAD** — read inputs (function parameters) — *Context*
- **COMPUTE** — pure math (function body) — *Information*
- **APPEND** — return new state as tuple — *Information + Causality*
- **ADVANCE** — fold over time steps — *Time*

**The Causal Irrecoverability Lemma** ([ADR-006](docs/adr/006-causal-irrecoverability.md)): mutable state is lossy compression of time. When you overwrite a value, the previous state is irrecoverably lost. PRIME avoids this by returning new state instead of mutating — every intermediate value remains recoverable.

No mutation. No side effects. No `&mut` in any public API. Same inputs always produce the same outputs. See [ADR-001](docs/adr/001-pure-functions-only.md), [ADR-003](docs/adr/003-four-temporal-operations.md).

```rust
use glam::Vec3;
use prime_random::prng_next;
use prime_sdf::{box_3d, smooth_union, sphere};
use prime_signal::smoothdamp;

// The seed IS the RNG. No class, no write head, no hidden state.
let (value, next_seed) = prng_next(42);

// Animation is a fold, not a mutation loop: 60 frames toward 10.
let (position, velocity) = (0..60).fold((0.0, 0.0), |(position, velocity), _frame| {
    smoothdamp(position, 10.0, velocity, 0.3, 1.0 / 60.0)
});
assert!(position > 9.0);

// Composition replaces inheritance.
let p = Vec3::new(1.0, 0.0, 0.0);
let ball = sphere(p, Vec3::ZERO, 0.5);
let block = box_3d(p, Vec3::new(1.0, 1.0, 0.0), Vec3::splat(0.3));
let distance = smooth_union(ball, block, 0.1);
```

## Crates

| Crate | Description | Functions | Tests |
|-------|-------------|-----------|-------|
| **prime-random** | Mulberry32 PRNG, distributions, Bridson, Monte Carlo, Halton | 27 | 116 |
| **prime-interp** | Lerp, smoothstep, steps in a straight line, 10 easing families, repeat, pingpong | 38 | 65 |
| **prime-signal** | Smoothdamp, spring, low/high pass, resonant filters, ringing tones, fades, decibels, delay reading, wave folder, soft limit, deadzone (f32/Vec2/Vec3) | 29 | 134 |
| **prime-osc** | LFO waveforms, band-limited saw/pulse/triangle, hard sync, ADSR and curved envelopes, pitch glides, note numbers and intervals | 22 | 94 |
| **prime-noise** | Perlin, simplex, FBM, Worley, curl noise (2D/3D) | 13 | 81 |
| **prime-color** | Oklab, sRGB, HSL/HSV, luminance, contrast, palette | 14 | 77 |
| **prime-splines** | Bezier, Catmull-Rom, B-spline, slerp, arc-length | 15 | 70 |
| **prime-spatial** | Ray-sphere/AABB/plane, frustum culling, AABB ops | 9 | 67 |
| **prime-voronoi** | Voronoi nearest, F1/F2, Lloyd relaxation, Delaunay | 4 | 29 |
| **prime-diffusion** | Ornstein-Uhlenbeck, geometric Brownian motion | 4 | 27 |
| **prime-dynamics** | Euler/RK4/RK45, Lorenz, Lotka-Volterra, SIR, Gray-Scott, L-systems, integration, root finding | 22 | 108 |
| **prime-sdf** | SDF primitives, CSG, smooth ops, domain transforms | 27 | 53 |
| **prime-tempo** | Beats, seconds, samples, ticks and bars, Euclidean rhythm, swing, repeats and loops, the tempo of a clock | 18 | 86 |
| **prime-render** | Sample-by-sample audio rendering, whole or in blocks | 4 | 29 |
| **prime-wasm** | Many of these functions for JavaScript, via WebAssembly | 158 | 66 |

**1,090 Rust tests. 900+ TypeScript tests. Zero `&mut` violations.**

## Quick Start

```toml
[dependencies]
prime-random = "1"
prime-interp = "1"
```

```rust
use prime_random::{prng_next, prng_gaussian, poisson_disk_2d, monte_carlo_1d};
use prime_interp::{lerp, ease_out_elastic, smoothstep};

// Deterministic RNG — same seed, same result, always
let (value, s1) = prng_next(42);
let (gaussian, s2) = prng_gaussian(s1);

// Poisson disk sampling with corrected area-uniform annulus
let (points, _seed) = poisson_disk_2d(42, 100.0, 100.0, 10.0, 30);

// Monte Carlo integration — pure fold, no mutation
let (integral, _seed) = monte_carlo_1d(42, |x| x.sin(), 0.0, std::f32::consts::PI, 10000);
assert!((integral - 2.0).abs() < 0.1);

// Easing and interpolation
let t = ease_out_elastic(0.7);
let blended = lerp(0.0, 100.0, smoothstep(0.0, 1.0, t));
```

## TypeScript

The TypeScript packages are not on npm yet, so point at this repository:

```json
{
  "dependencies": {
    "@prime/prime-random": "github:bwyard/prime#dev"
  }
}
```

```typescript
import { prngNext, prngGaussian, poissonDisk2d, monteCarlo1d } from '@prime/prime-random'

// Identical Mulberry32 algorithm — same seed, same output as Rust
const [value, s1] = prngNext(42)
const [gaussian, s2] = prngGaussian(s1)

// Bridson with area-uniform annulus sampling
const [points, seed] = poissonDisk2d(42, 100, 100, 10)

// Monte Carlo — closures work natively in TS
const [integral, _] = monteCarlo1d(42, Math.sin, 0, Math.PI, 10000)
```

## Benchmarks

Measured with Criterion 0.8 (`cargo bench -p prime-random`):

| Operation | Time | vs Mutable |
|-----------|------|------------|
| prng_next | 1.3 ns | 1.3× |
| prng_gaussian | 0.4 ns/chain | 1.0× |
| Monte Carlo n=10K | 88 µs | ~1.1× |
| Bridson 100×100 | 1.19 ms | ~4× |
| weighted_choice n=100 | 102 ns | ~1.0× |

Pure functions have zero overhead for point operations. Spatial algorithms (Bridson) pay ~4× from immutable state reconstruction — still sub-frame at 60fps.

## Documentation

- **`docs/math/`** — formulas and derivations for every algorithm (12 files)
- **`docs/adr/`** — architecture decision records (see below)
- The handoff document is private and not included in this repository

## Architecture

```text
docs/
├── math/           # LaTeX formulas and derivations for every algorithm
│   ├── prime-random.md
│   ├── prime-interp.md
│   └── ... (12 files)
├── adr/            # Architecture decision records
│   ├── 001-pure-functions-only.md
│   ├── 002-seed-as-thread.md
│   ├── 003-four-temporal-operations.md
│   ├── 004-cross-language-determinism.md
│   ├── 005-receiver-model.md
│   ├── 006-causal-irrecoverability.md
│   └── 007-advance-exception.md
└── ROADMAP.md      # Phase-by-phase delivery plan
```

**Design decisions:**

- **No `&mut`** — state flows through return tuples ([ADR-001](docs/adr/001-pure-functions-only.md))
- **Seed = capability** — who holds the seed controls the sequence ([ADR-002](docs/adr/002-seed-as-thread.md))
- **LOAD/COMPUTE/APPEND/ADVANCE** — the only four operations needed ([ADR-003](docs/adr/003-four-temporal-operations.md))
- **Cross-language determinism** — Rust and TypeScript produce identical outputs ([ADR-004](docs/adr/004-cross-language-determinism.md))
- **Receiver model** — pure functions receive context, never reach for it ([ADR-005](docs/adr/005-receiver-model.md))
- **Causal irrecoverability** — mutable state is lossy compression of time ([ADR-006](docs/adr/006-causal-irrecoverability.md))
- **ADVANCE-EXCEPTION** — controlled `while` loops for data-dependent termination ([ADR-007](docs/adr/007-advance-exception.md))

## Building

```bash
cargo xtask tools        # the tools the checks need, once per computer
cargo xtask hooks        # run the checks before every commit
cargo xtask check        # format, lints, tests, dependencies
cargo bench -p prime-random
pnpm lint && pnpm typecheck && pnpm test
```

`cargo xtask` alone lists every task. What the tests cover, and how, is in [TESTING.md](TESTING.md). When which version number goes up, and what we promise about it, is in [VERSIONING.md](VERSIONING.md).

## License

MIT
