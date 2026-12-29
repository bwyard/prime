# PRIME Roadmap
Last updated: 2026-12-26

Pure math foundation for the FORM / SCORE / STAGE ecosystem.
Each phase ends with a PR into `dev`. Between each phase, a **review session**
walks through the code and PR before merging — intended to build Rust fluency.

---

## Branch strategy

```
main   ← releases only (merged from dev), see VERSIONING.md
dev    ← all PRs land here
feature/phase-N-<crate>  ← one branch per phase
```

---

## What belongs in PRIME

Math only: numbers in, numbers out. A new function has to pass one question: **does it need to know what an instrument, a song, a game or a style is?** If it does, it is not PRIME.

| In PRIME | Not in PRIME, but in the program that uses it |
|---|---|
| An oscillator, a filter, an envelope, a wave folder, a delay read | A bass, a kick drum, a reverb with a name |
| Beats to seconds, a note number to a frequency | Note names, scales, chords |
| Hits spread evenly over steps, swing by any share, repeats inside a step | A rhythm with a name, a swing chosen for a style |
| Curves, noise, chaos, distances | What they are used for |

A table that somebody chose by ear or by eye belongs to the program too. That is why instruments, scales and chords are in Score's engine.

---

## Crate inventory

### PRIME — pure math (no game concepts, no audio, no graphics pipeline)

| Crate | Description | Status |
|---|---|---|
| `prime-sdf` | SDF primitives, CSG, domain transforms | ✅ Done — 43 tests |
| `prime-random` | Mulberry32 RNG, distributions, Bridson, Monte Carlo, Halton | ✅ Done — 60+ tests, benchmarked |
| `prime-interp` | Easing functions, lerp, smoothstep, remap, pingpong | ✅ Done — 48 tests |
| `prime-signal` | Smoothdamp, spring, low/high pass, deadzone (f32/Vec2/Vec3) | ✅ Done — 36 tests |
| `prime-osc` | LFO waveforms (sine/cos/tri/saw/square), ADSR envelope | ✅ Done — 34 tests |
| `prime-tempo` | Beats, seconds, samples, ticks and bars for one tempo, Euclidean rhythm, swing, repeats and loops, the tempo of a clock | ✅ Done — 86 tests |
| `prime-render` | A pure step function played sample by sample, whole or in blocks | ✅ Done — 29 tests |
| `prime-noise` | Perlin, Simplex, FBM, Worley, curl noise (2D/3D) | ✅ Done — 74 tests |
| `prime-color` | Oklab, sRGB, HSL/HSV, luminance, contrast, palette | ✅ Done — 70 tests |
| `prime-splines` | Bézier, Catmull-Rom, B-spline, slerp, arc-length | ✅ Done — 56 tests |
| `prime-spatial` | Ray tests, AABB, frustum cull (sphere + AABB) | ✅ Done — 39 tests |
| `prime-voronoi` | Voronoi nearest, F1/F2, Lloyd relaxation | ✅ Done — 16 tests |
| `prime-diffusion` | Ornstein-Uhlenbeck, GBM (uses prime-random Mulberry32) | ✅ Done — 23 tests |
| `prime-dynamics` | Euler/RK4, Lorenz, Rössler, Duffing, Lotka-Volterra, SIR, Gray-Scott | ✅ Done — 45 tests |

### STAGE — game domain systems (depends on PRIME)

| Crate | Description | Status |
|---|---|---|
| `stage-loop` | Fixed tick, accumulator, interpolation | stub |
| `stage-quest` | Quest graphs, topological sort | stub |
| `stage-combat` | Damage, stats, curves | stub |
| `stage-economy` | Loot tables, price curves | stub |
| `stage-ai` | Utility AI, FSM, influence maps | stub |
| `stage-proc` | Dungeon gen, BSP, biome assignment | stub |
| `stage-nav` | A*, flow fields, SDF navigation | stub |

### TypeScript packages (pure TS ports — WASM backend deferred)

One package per Rust crate. Pure TS implementation now; WASM swap-in later
without breaking the public API. Cross-language determinism tests required:
Rust output is the reference, TS must match.

| Package | Notes |
|---|---|
| `@prime/*` | Mirror of each prime-* crate |
| `@stage/*` | Mirror of each stage-* crate |
| `stage-world` | TS-only — live game state container (no Rust counterpart). Design deferred to Phase 6. |

---

## Dependency map

```
prime-random  ──► prime-diffusion, prime-noise, prime-dynamics (seeded sampling)
prime-interp  ──► SCORE (lerp/easing), stage-loop
prime-signal  ──► SCORE (smoothdamp), stage-ai
prime-osc     ──► SCORE (LFO/ADSR)
prime-tempo   ──► SCORE, synth deck (beats, samples, ticks, steps)
prime-sdf ✅  ──► FORM (already live)
prime-spatial ──► FORM, stage-nav
prime-splines ──► FORM, stage-nav
prime-noise   ──► FORM, stage-proc
prime-color   ──► FORM
prime-voronoi ──► stage-proc, stage-ai
prime-diffusion ──► FORM (soft shadows, AO), SCORE (granular synthesis), stage-proc
prime-dynamics  ──► SCORE (chaos math), FORM (reaction-diffusion), stage-ai, stage-proc
stage-loop    ──► all STAGE crates
stage-world   ──► idle-hero (TS state bridge)
stage-quest/combat/economy ──► idle-hero Phase 3+
stage-ai/proc/nav ──► idle-hero Phase 5+
```

---

## Phase plan

### Phase 0 — Scaffold + prime-sdf ✅
**Done.** Cargo workspace, pnpm workspace, 17 crate stubs, 21 TS package stubs.
`prime-sdf` fully implemented: 40 unit tests + 3 doc-tests.
`cargo test --workspace` green on MSVC toolchain.

---

### Phase 1 — Core determinism + interpolation ✅
**Done.** PRs #22, #24, #25 merged.

#### `prime-random` ✅
- Mulberry32 PRNG: `prng_next(seed) -> (f32, u32)` — pure seed threading
- Distributions: Gaussian (Box-Muller), exponential, disk/annulus uniform
- Bridson's Poisson disk sampling with area-uniform annulus correction
- Monte Carlo integration (plain + stratified), Welford variance
- Quasi-random: van der Corput, Halton 2D/3D
- CausalStep<T> for backward traversal of deterministic sequences
- 15 statistical validation tests (chi-square, KS, Jarque-Bera, Anderson-Darling)
- Criterion benchmarks (8 benchmark groups)
- 60+ unit tests, 23 doc tests

#### `prime-interp` ✅
- lerp, lerp_clamped, inv_lerp, remap, repeat, pingpong
- smoothstep, smootherstep
- 10 easing families: quad, cubic, quart, quint, sine, expo, circ, elastic, bounce, back
- 48 tests

---

### Phase 2 — Game feel + oscillation ✅
**Done.** PR #25 merged.

#### `prime-signal` ✅
- smoothdamp, spring, low_pass, high_pass, deadzone
- Vec2/Vec3 variants for smoothdamp and spring
- 36 tests

#### `prime-osc` ✅
- LFO: sine, cosine, triangle, sawtooth, square (with duty cycle)
- ADSR envelope state machine
- 34 tests

---

### SCORE wiring — import from PRIME
**Status:** Ready. PRIME APIs are stable. SCORE can import from `dev` branch.

---

### Phase 3 — Space + curves ✅
**Done.** PR #25 merged.

#### `prime-spatial` ✅
- ray_sphere, ray_aabb, ray_plane
- aabb_overlaps, aabb_contains, aabb_union, aabb_closest_point
- frustum_cull_sphere, frustum_cull_aabb
- 39 tests

#### `prime-splines` ✅
- bezier_quadratic/cubic (1D + 3D), hermite, catmull_rom, b_spline_cubic, slerp
- Arc-length: bezier_cubic_arc_length, bezier_cubic_t_at_length (1D + 3D)
- 56 tests

---

### Phase 4 — Procedural + stochastic ✅
**Done.** PR #25 merged.

#### `prime-noise` ✅
- value_noise, perlin, simplex (2D/3D), fbm (2D/3D), worley, domain_warp (2D/3D)
- curl_2d, curl_3d (divergence-free vector fields)
- 74 tests

#### `prime-voronoi` ✅
- voronoi_nearest_2d, voronoi_f1_f2_2d, lloyd_relax_step_2d
- delaunay_2d (Bowyer-Watson), added in 1.1.0
- 16 tests

#### `prime-diffusion` ✅
- ou_step, ou_step_seeded, gbm_step, gbm_step_seeded
- Uses prime-random Mulberry32 (unified PRNG, u32 seeds)
- 23 tests

---

### Phase 5 — Color ✅
**Done.** PR #25 merged.

#### `prime-color` ✅
- sRGB ↔ linear, sRGB ↔ Oklab, sRGB ↔ HSL, sRGB ↔ HSV
- oklab_mix (perceptual interpolation)
- luminance (BT.709), contrast_ratio (WCAG)
- palette_complementary, palette_triadic, palette_analogous
- 70 tests

---

### Phase 6 — Dynamics ✅
**Done.** PR #25 merged.

#### `prime-dynamics` ✅
- ODE solvers: euler_step, rk4_step, rk4_step3
- Chaos: lorenz_step, rossler_step, duffing_step
- Biological: lotka_volterra_step, sir_step
- Discrete: logistic map
- Reaction-diffusion: gray_scott_step
- L-systems: lsystem_step, lsystem_generate, and van_der_pol_step, added in 1.1.0
- 45 tests

---

### Phase 7 — STAGE foundation
**Branch:** `feature/phase-7-stage-loop`
**Target:** 2026-05-12
**Unlocks:** All other STAGE crates, idle-hero integration possible

#### `stage-loop`
- `FixedTick { tick: u64, dt: f32 }` — canonical game tick
- Fixed-timestep accumulator: `Accumulator::update(elapsed) -> Vec<FixedTick>`
- Interpolation alpha: `alpha(accumulator, fixed_dt)`
- `stage-input` (TS package) — input state snapshot, action mapping, digital/analog

**Review session after PR.**

---

### Phase 8 — STAGE game systems
**Branch:** `feature/phase-8-stage-systems`
**Target:** 2026-05-26
**Unlocks:** idle-hero Phase 3+ imports

#### `stage-quest`
- Quest node: `QuestNode { id, prerequisites: Vec<id>, state }`
- Topological sort: `topo_sort(nodes)` → ordered execution list
- Prerequisite validation, cycle detection

#### `stage-combat`
- `damage(base, armor, variance, rng)` — damage formula
- Stat curves: `stat_at_level(base, growth, level)`
- Hit chance: `hit(accuracy, evasion)`
- Critical: `critical(crit_chance, crit_mult, damage, rng)`

#### `stage-economy`
- Loot table: `LootTable { entries: Vec<(item_id, weight)> }` + `roll(rng)`
- Price curve: `price_at(base, supply, demand, curve_type)`
- Inflation model

**Review session after PR.**

---

### Phase 9 — STAGE AI + proc
**Branch:** `feature/phase-9-stage-ai-proc-nav`
**Target:** 2026-06-09
**Unlocks:** idle-hero Phase 5+ imports

#### `stage-ai`
- Utility AI: `score_action(considerations: &[f32]) -> f32` (geometric mean)
- FSM: `StateMachine<S, E>` + `transition(event)`
- Influence map: 2D grid + `propagate(sources, decay)`

#### `stage-proc`
- BSP dungeon: `bsp_split(room, min_size, rng)` → `Vec<Room>`
- Biome assignment: `biome(temperature, humidity)` → `BiomeId`
- Room connector, corridor generation

#### `stage-nav`
- A* pathfinding: `astar(grid, start, goal)` → `Option<Vec<Vec2>>`
- Flow field: `FlowField::build(grid, goal)` + `direction_at(pos)`
- SDF-aware navigation: `sdf_nav_step(pos, sdf, flow_field)`

**Review session after PR.**

---

### Phase 10 — TypeScript ports ✅
**Done.** PR #25 merged.

All 14 crates have a TS package. Cross-language tests for every crate.
`prime-wasm` binds 158 functions. What it and the TS packages leave out is listed with reasons in
`xtask/src/parity.rs`. `let` and `while` appear only where an ADVANCE-EXCEPTION is marked (ADR-007).

---

### Phase 11 — Publish
- ✅ `cargo publish` all PRIME crates of that time in dependency order (1.1.1, 2026-04-05)
- ✅ `cargo publish` 1.2.0 of all PRIME crates, `prime-tempo` for the first time (2026-12-26)
- ✅ `cargo publish` 1.3.0 of all PRIME crates (2026-12-27)
- ✅ `cargo publish` 1.4.0 of all PRIME crates (2026-12-28)
- `pnpm publish` all TS packages
- `cargo publish` STAGE crates
- crates.io + npm README, examples, docs

---

## Key milestones

| Date | Milestone | Status |
|---|---|---|
| 2026-03-17 | Phase 0 done — scaffold + prime-sdf | ✅ |
| 2026-03-28 | Phases 1-6 done — all PRIME crates implemented | ✅ |
| 2026-03-28 | Phase 10 done — all TS ports complete | ✅ |
| 2026-03-28 | Math docs complete — 11 files with formulas/derivations | ✅ |
| 2026-03-28 | ADRs complete — 7 architecture decision records | ✅ |
| 2026-03-28 | Benchmarks — Criterion 0.8, statistical validation | ✅ |
| — | Phase 7 — STAGE foundation (stage-loop) | Pending (separate repo) |
| — | Phase 8 — STAGE game systems | Pending (separate repo) |
| — | Phase 9 — STAGE AI + proc | Pending (separate repo) |
| 2026-04-05 | Phase 11 — PRIME crates on crates.io (1.1.1) | ✅ |
| 2026-12-26 | Phase 11 — PRIME crates 1.2.0 on crates.io, with `prime-tempo` | ✅ |
| 2026-12-27 | Phase 11 — PRIME crates 1.3.0 on crates.io: hard sync, ladder filter, delay reading, wave folder, soft limit, note numbers, envelope restart, rhythm | ✅ |
| 2026-12-28 | Phase 11 — PRIME crates 1.4.0 on crates.io: diode ladder, ladder that bends, ringing tones and fades, envelope level, centered pulse, tempo of a clock | ✅ |
| — | Phase 11 — TypeScript packages on npm, STAGE crates on crates.io | **Next** |

## Deferred items

| Item | Reason |
|---|---|
| Simplex 4D | Not needed by current consumers (SCORE/FORM) |
