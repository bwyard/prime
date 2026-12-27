# PRIME — Claude Code Project Guide
Last updated: 2026-03-17

Read claude-resources/CLAUDE.md first, then this file.

---

## What is PRIME?

Pure math foundation for the FORM/SCORE/STAGE ecosystem. No game concepts, no audio, no graphics pipeline.

```
PRIME   pure math foundation  ← this repo
SCORE   audio framework       → imports prime-osc, prime-interp, prime-signal, prime-random
FORM    graphics framework    → imports prime-sdf, prime-noise, prime-color, prime-spatial
STAGE   game systems          → imports PRIME + FORM + SCORE
```

**Dependency rule:** arrows go downward only. PRIME knows nothing about SCORE, FORM, or STAGE. No circular dependencies ever.

**The rule that overrides everything:**
- "distance from point to sphere" → PRIME (pure geometry)
- "damage reduced by armor rating" → STAGE (requires game concept of armor)
- When in doubt, put it in PRIME. Easier to move math up into STAGE than to untangle game concepts from a math library.

---

## Workspace structure

```
prime/
├── Cargo.toml              # Cargo workspace — all Rust crates
├── package.json            # pnpm workspace root
├── pnpm-workspace.yaml
├── crates/
│   ├── prime-sdf/          # SDF primitives + CSG + domain transforms  ← ACTIVE
│   ├── prime-noise/        # Perlin, Simplex, FBM, Worley, curl        ← stub
│   ├── prime-color/        # Oklab, sRGB, HSL/HSV, palette             ← stub
│   ├── prime-splines/      # Bezier, Catmull-Rom, B-spline, slerp      ← stub
│   ├── prime-signal/       # smoothdamp, spring, low_pass, deadzone    ← stub
│   ├── prime-random/       # Mulberry32 RNG, distributions, Bridson, MC, Halton  ← ACTIVE
│   ├── prime-interp/       # easing, lerp, smoothstep                  ← stub
│   ├── prime-tempo/        # beats, seconds, samples, ticks, bars       ← ACTIVE
│   ├── prime-osc/          # LFO shapes, ADSR envelope                 ← stub
│   ├── prime-spatial/      # ray tests, AABB, frustum cull             ← stub
│   └── prime-voronoi/      # Voronoi, Delaunay, Lloyd relaxation       ← stub
│   # stage-* crates moved to development/stage/ (separate workspace)
│   # STAGE imports prime as a path dependency
├── packages/               # TypeScript packages (WASM wrappers + pure TS)
│   └── (see pnpm-workspace.yaml)
└── docs/
    └── math/               # one .md per crate — formulas, derivations
```

---

## Implementation priority order

1. `prime-random` — **implemented** (Mulberry32 PRNG, distributions, Bridson, Monte Carlo, quasi-random)
2. `prime-interp` — easing/lerp (extracted from SCORE too)
3. `prime-signal` — smoothdamp + spring (game feel foundation)
4. `prime-sdf` — already implemented, migrate done ✓
5. `prime-noise`, `prime-color`, `prime-splines`, `prime-spatial`, `prime-osc`, `prime-voronoi`
6. `stage-loop` — unblocks all other STAGE crates
7. `stage-input` — pure TypeScript, 300 lines
8. `stage-quest`, `stage-combat`, `stage-economy`, `stage-ai`, `stage-proc`, `stage-nav`

---

## Code conventions — MANDATORY

Every public function is pure: LOAD inputs, COMPUTE a result, return new state. No mutation, no side effects.

```
Pattern:                 What it means in PRIME:
LOAD    ← read input     function parameters
COMPUTE ← pure math      function body
APPEND  ← write new fact return new state as tuple
ADVANCE ← move forward   reduce/fold over time steps
```

### Rules

1. **No `&mut` in public function signatures.** Functions take values in, return values out.
   - Wrong: `pub fn smoothdamp(velocity: &mut f32) -> f32`
   - Right: `pub fn smoothdamp(velocity: f32) -> (f32, f32)` — new state returned, old untouched

2. **No mutation of external state.** Never write to caller-owned memory.

3. **Deterministic.** Same inputs always produce the same output. No hidden state.

4. **No side effects.** No printing, no I/O, no global state, no clocks.

5. **prime-random: no classes, no mutable write head.**
   The seed IS the RNG. `prng_next(seed) → (value, next_seed)` threads state forward.
   No class, no mutation anywhere. Includes: distributions (Gaussian, exponential),
   geometric sampling (disk, annulus), Monte Carlo integration, quasi-random sequences (Halton).

6. **TypeScript: no `let` — use `const` only.** Production code AND tests.
   - Fold pattern: `Array.from({ length: N }).reduce((state) => step(state, dt), init)`
   - Tuple destructuring `const [a, b] = fn()` threads state explicitly between steps.
   - Exceptions: `while`/`for` loops where termination is data-dependent (Bridson-class algorithms, adaptive ODE solvers, bounded convergence loops like Newton-Raphson and bisection) — mark with `// ADVANCE-EXCEPTION`. Mutation must be local to the function; same inputs always produce the same output.

### Flag these patterns

```rust
// ❌ wrong — mutates caller's state
pub fn smoothdamp(vel: &mut f32) -> f32 { ... }

// ❌ wrong — mutates slice in place
pub fn shuffle(slice: &mut [T]) { ... }

// ✅ right — returns new state as tuple
pub fn smoothdamp(vel: f32) -> (f32, f32) { ... }

// ✅ right — returns new collection
pub fn shuffled<T: Clone>(slice: &[T]) -> Vec<T> { ... }
```

```typescript
// ❌ wrong — mutable pointer
let [pos, vel] = [0, 0]
for (let i = 0; i < 200; i++) [pos, vel] = smoothdamp(pos, 10, vel, 0.3, 0.016)

// ✅ right — fold
const [pos] = Array.from({ length: 200 }).reduce(
  ([p, v]: [number, number]) => smoothdamp(p, 10, v, 0.3, 0.016),
  [0, 0] as [number, number],
)
```

---

## Code standards

### Rustdoc — MANDATORY on every public function

Every public function must have:
- One-line description
- Math formula (if non-obvious)
- Doc test with concrete input/output

Keep it concise. The math formula IS the documentation — don't restate
what the type signature already says. Omit `# Arguments` / `# Returns`
when they're obvious from the signature.

Complex algorithms (Bridson, Monte Carlo) should include performance
notes and edge case documentation.

### Testing — every public function needs:
- outside test
- inside test
- on-surface test (where applicable)
- edge case

Use `const EPSILON: f32 = 1e-5` for float comparisons.

### Lints
All crates are on the 2024 edition and take their lints from the root `Cargo.toml`, with `[lints] workspace = true`.
Where a lint is wrong, use `#[expect(..., reason = "...")]` on that one item.

### Cross-language determinism
For functions in both Rust and TypeScript, add a cross-language test in the TS package.
Values from Rust implementation are the reference. If Rust changes, update TS test values.

TypeScript and WASM are on hold: write new public functions in Rust only. What already exists there stays, and still has
to agree with Rust. Put the name of a new function in `tests/values/rust-only.txt`, or `cargo xtask check` fails.
`prime-osc`, `prime-signal` and `prime-render` need that only for functions with stored results.

---

## What NOT to do without being asked

- No serde on any crate until API is stable
- No async/tokio — all math is synchronous pure functions
- No publishing to crates.io or npm without Bree — **all packages publish together as a batch, never individually**
- Tags and published versions come from `main`, never from `dev`. When `dev` is ready, `main` is brought up to date first, with a merge commit
- No breaking changes and no 2.0.0 without Bree. `VERSIONING.md` says what breaks code and what to do instead
- No stage-nav before prime-sdf and prime-spatial are complete
- No web server, HTTP, or networking in any crate

## Consumer dependency strategy

**Rust crates** — crates.io has 1.1.1 of every crate except `prime-tempo`, which is new in 1.2.0. A consumer that needs what is on
`dev` and not published yet uses a git dependency:
```toml
prime-random = { git = "https://github.com/bwyard/prime", branch = "dev" }
```

**TypeScript packages** — not on npm yet. Use a GitHub URL dependency:
```json
"@prime/prime-random": "github:bwyard/prime#dev"
```
This tells pnpm/npm to pull directly from the prime repo's `dev` branch.
No npm account or publish step — just point at the repo.

When all packages are stable and API-frozen, publish the whole batch to npm at once.

---

## Commands

```bash
export PATH="$PATH:/c/Users/bwyar/.cargo/bin"

# Everything CI wants before a merge: format, lints, tests, dependencies
cargo xtask check

# Test one crate
cargo test -p prime-sdf

# Benchmark one crate
cargo bench -p prime-random

# All tasks
cargo xtask

# Docs
cargo doc -p prime-sdf --open
```

---

## Relation to FORM

`form/crates/form-sdf` is now a thin re-export of `prime-sdf`:
```rust
pub use prime_sdf::*;
```
All SDF logic lives here. FORM imports prime-sdf as a path dependency during development.
prime-sdf is on crates.io, so FORM can switch to that.
