# prime — Changelog

## Unreleased

### Features

- **prime-osc:** how many times higher a sound gets when it goes up by so many semitones (`semitones_to_ratio`), in Rust only
- **prime-interp:** a step in a straight line toward a value, which never goes past it and arrives exactly (`step_toward`), in Rust only
- **prime-signal:** decibels to a factor (`db_to_gain`), in Rust only

## 1.4.0

### Features

- **prime-signal:** the diode ladder of an acid bass (`diode_ladder_step`, or `diode_ladder_tuning` and `diode_ladder_tuned_step` to work out the cutoff once), in Rust only
- **prime-signal:** the ladder with a bend in each of its four stages (`transistor_ladder_step`, or `ladder_tuning` and `transistor_ladder_tuned_step` to work out the cutoff once), in Rust only
- **prime-signal:** a tone that is struck and dies away in so many seconds (`ring_step`, or `ring_tuning` and `ring_tuned_step` to work out its pitch and length once), and what is left of a sound that fades in so many seconds (`fade_factor`), in Rust only
- **prime-osc:** the level of an envelope from its state, also during its release (`adsr_level`), and a pulse around 0, whose width can move without a thump (`centered_pulse_step`), in Rust only
- **prime-signal:** how many samples the one-pole low-pass delays a tone (`low_pass_delay`), to keep a string or pipe with that filter in its loop in tune, in Rust only
- **prime-tempo:** the tempo of ticks that arrive, such as those of a MIDI clock (`ticks_to_bpm`), in Rust only

### Fixes

- **prime-random:** `poisson_disk_2d` no longer copies its grid for every point. The points are exactly the same. An area of 500 × 500 with points 5 apart takes 19 ms, where it took 241
- **prime-random:** `poisson_disk_2d` with a distance of 0 has no points, where it never ended

### Documentation

- **prime-signal, prime-osc:** formulas that could not be read on their maths pages
- **prime-osc:** where the level of an envelope is during its release, the mean of a pulse, and how loud the false tones of hard sync are
- **prime-signal:** from which resonance the ladder sings and how loud, and how much darker it is high up than an analog one
- **prime-tempo:** how to get whole ticks back from `unswing` at a share of 2/3

## 1.3.0

### Features

- **prime-osc:** band-limited hard sync (`sync_saw_step`, `sync_pulse_step`), note numbers to frequencies and back (`note_to_freq`, `freq_to_note`), starting an envelope again without a click (`adsr_restart`), and rounding off a jump of any height in a wave of your own (`jump_rounding`)
- **prime-signal:** a ladder low-pass with 12 and 24 dB outputs (`ladder_step`, or `ladder_tuning` and `ladder_tuned_step` to work out the cutoff once), reading a delay line between two samples (`delay_read`), a wave folder with fewer false tones (`fold_step`), a soft limit (`soft_limit`), and a low-pass with a coefficient worked out before (`low_pass_coefficient`, `low_pass_step`)
- **prime-tempo:** hits spread evenly over steps, known as Euclidean rhythm (`euclidean_hit`), a pattern that starts later (`rotate_step`), equal repeats inside a step and back (`ratchet`, `ratchet_position`), swing and back (`swing`, `unswing`), and the place inside a loop (`loop_position`)
- **prime-wasm:** all of the above, without `prime-tempo`

### TypeScript

- **prime-osc:** `syncSawStep`, `syncPulseStep`, `noteToFreq`, `freqToNote`, `adsrRestart` and `jumpRounding`
- **prime-signal:** `ladderStep`, `ladderTuning`, `ladderTunedStep`, `delayRead`, `foldStep`, `softLimit`, `lowPassCoefficient` and `lowPassStep`, with `LADDER_REST` as the state to start from
- **prime-tempo:** what is new in this version is in Rust only

## 1.2.0

### Features

- **prime-osc:** band-limited saw, pulse and triangle (`saw_step`, `pulse_step`, `triangle_step`), curved envelopes (`exp_curve`, `adsr_curve_step`) and pitch glides (`glide`)
- **prime-signal:** resonant state-variable filter (`svf_step`)
- **prime-tempo:** a new crate for musical time: beats, seconds, samples, ticks and bars
- **prime-render:** `samples`, a render without an end that does not allocate, for audio that arrives in blocks
- **prime-wasm:** everything new in prime-osc, prime-signal and prime-tempo: `saw_step`, `pulse_step`, `triangle_step`, `exp_curve`, `glide`, `adsr_curve_step`, `svf_step`, and the ten functions of prime-tempo

### Bug Fixes

- **prime-random:** a draw is always below 1, and a range never returns its upper end
- **prime-dynamics:** `rk45_adaptive` ends when the equation gives no number, instead of running forever
- **prime-dynamics:** `newton_raphson` finds roots far from zero. It used to return its start as the root
- **prime-osc:** an envelope that is triggered again during its release starts its attack from the beginning
- **prime-wasm:** `prng_range_usize` and `poisson_disk_2d` no longer cut a count off at 32 bits when a 64-bit program calls them from Rust. In a browser nothing changes

### Performance

- **prime-osc:** oscillators wrap their phase without a library call

### Other

- All crates are on the 2024 edition and share one set of strict lints
- Pure functions are marked `#[must_use]`, so the compiler warns about a result that is thrown away
- The crates are built and tested with the newest stable Rust. Older versions may work, but nothing checks them
- The examples in every README are correct, and run as tests
- Every crate contains the MIT license
- **prime-sdf, prime-signal:** the vectors in their functions are those of glam 0.34. A program that passes its own needs glam 0.34 too. That breaks code in a minor version, once, because no other project on crates.io uses these two
- `cargo xtask check` fails when a public Rust function is missing in TypeScript or in prime-wasm, unless `xtask/src/parity.rs` says why
- `VERSIONING.md` says which version number goes up when, and what breaks code

### TypeScript

- The packages have the same version as the crates from now on
- The packages build themselves when installed from GitHub
- **prime-tempo:** a new package, `@prime/prime-tempo`, with all ten functions. Every result is the one of Rust, to the last bit
- **prime-osc:** `sawStep`, `pulseStep`, `triangleStep`, `expCurve`, `glide` and `adsrCurveStep`
- **prime-signal:** `svfStep`, with `SVF_REST` as the state to start from
- **prime-render:** `samples`, a render without an end
- **prime-random:** the 64-bit draws take a `bigint` seed, and then give the same chain as Rust. `prngGaussian64` now gives the numbers of Rust with any seed, so its results change
- **prime-random:** `memoize1d` continues the line below its range, like Rust, instead of giving `NaN`
- **prime-dynamics:** the two fixes above
- `@prime/prime-random` also has its built files in the repository, for tools that skip that build

## 2026-03-29 (all commits)

### Features

- 64-bit PRNG tests + dynamics TS port updates (2257edc)
- **prime-random:** add SplitMix64 (2^64 period) + memoize_1d (969b5de)
- **prime-dynamics:** add numerical calculus + Van der Pol + benchmarks (fe0e102)
- add Criterion benchmarks for prime-dynamics and prime-voronoi (9cfa941)
- **prime-voronoi:** add Bowyer-Watson Delaunay triangulation (3dc27e4)
- **prime-dynamics:** add L-system string rewriting (b6b5060)
- Bridson im::Vector optimization, ADR-006/007, README update (af4c8b2)
- CausalStep<T> type + receiver model docs + ADR-005 (4c6b753)
- WASM bindings for Phase 2-6 + architecture decision records (17e96d9)
- **ts:** Phase 10 — complete batch 3 tests + diffusion PRNG unification (b5be424)
- **ts:** Phase 10 — update TS ports for prime-dynamics, prime-spatial, prime-splines (0f4a784)
- **ts:** Phase 10 — update TS ports for prime-signal, prime-osc, prime-interp (097fa43)
- **ts:** Phase 10 — update TS ports for prime-noise, prime-color, prime-voronoi (28ea695)
- additional Phase 3/5 completions from parallel agents (616d1e7)
- complete Phases 2-6 — add missing ROADMAP functions across 6 crates (c309abf)
- **prime-interp:** add missing Phase 1 functions, complete doc-tests (d1f2c37)
- **prime-random:** add distributions, quasi-random, Monte Carlo, fix Bridson (71dc0e9)
- **prime-wasm:** add WASM bindings for all prime crates + CI job (00a1a34)
- **prime-voronoi:** Voronoi nearest-neighbor, F1/F2 distances, Lloyd relaxation (5313880)
- **prime-diffusion:** Ornstein-Uhlenbeck and geometric Brownian motion (40c54b4)
- **prime-splines:** implement Bezier, Hermite, Catmull-Rom, B-spline, slerp (095db0c)
- **prime-noise:** add 3D noise, simplex, and domain warping (e0b3ec2)
- **prime-dynamics:** implement dynamical systems and numerical integration (fc14b94)
- **prime-render:** pure sample-level scan loop — ADVANCE evaluator (d2abac8)
- **ts-ports:** prime-noise, prime-color, prime-spatial TypeScript ports (fa4605e)
- **prime-spatial:** ray tests, AABB, frustum cull — unblocks Form (91df676)
- **prime-color:** Oklab, sRGB, HSL — pure color math, zero deps (623ff00)
- **prime-noise:** value noise, Perlin, FBM, Worley — pure, zero deps (af47955)
- **prime-osc:** LFO shapes + ADSR envelope — unblocks Score (9671d5f)
- **prime-signal:** smoothdamp, spring, lowpass, highpass, deadzone (563440e)
- **prime-interp:** easing + interpolation — Rust + TS, full test coverage (6f3fffd)
- **prime-random:** pure Mulberry32 — no class, APPEND/ADVANCE only (db0b1be)

### Bug Fixes

- use std::hint::black_box for criterion 0.8, fix clippy in prime-noise (b6f4570)
- **thesis:** self-contained eslint config — no file: dependency (b2420be)
- **prime-random:** noUncheckedIndexedAccess compatibility — non-null assertions + loose null check (cfa3922)
- **thesis:** remove mut params from private helpers hash_u32 and hsl_component (2e16950)
- **prime-voronoi:** fix typecheck error in voronoiF1F2_2d parity test (b35374b)
- **prime-splines:** remove --passWithNoTests from test script (9b024ac)
- vitest --passWithNoTests for stub packages (sdf, splines, voronoi) (537dcc1)
- rng.test.ts prngBool reduce return type annotation (f1ec24a)
- remaining clippy + TS type annotation issues (dddc4a8)
- noise fbm2d callback return type annotation for TS strict overload resolution (14c40fe)
- CI — clippy excessive_precision + map_or + TS Array.from<null> type inference (a7a93a5)

### Performance

- revert im::Vector — Vec clone faster at Bridson grid sizes (68b2bc7)
- **prime-random:** thesis-pure Bridson, add stratified MC integration (b2d8eae)

### Refactoring

- **prime-diffusion:** unify PRNG with prime-random Mulberry32 (1422f59)
- **prime-random:** replace let/while with successors utility in TS Bridson (2af35dd)

### Tests

- add 7 rigorous statistical tests for academic/production standards (75bcbe2)
- add 8 statistical validation tests for thesis proof (517ac99)
- add receiver model golden fixture tests (0f15287)

### Documentation

- **audit:** TS bindings audit + CLAUDE.md ADVANCE-EXCEPTION clarification (d03d8ab)
- update ROADMAP — all PRIME phases complete (9d1d00e)
- add README for release (da11035)
- math reference for prime-splines (cac902d)
- complete math reference for all remaining crates (471d94a)
- math reference for prime-interp, prime-signal, prime-osc (0204555)
- update prime-random benchmarks with post-merge numbers (006630a)
- write prime-random mathematical reference for thesis (16607b8)
- **prime:** document batch publish policy + GitHub dep strategy for consumers (adccecb)

### Chores

- upgrade glam 0.27 → 0.32, criterion 0.5 → 0.8 (998e6b3)
- trim remaining rustdoc bloat on MC and Bridson functions (f08d516)
- trim rustdoc bloat, remove dead deps, update CLAUDE.md (79c9711)
- scrub research language from comments + add NOTICE file (a995f1c)
- migrate thesis enforcement to shared ESLint config (8ce575d)
- add thesis-check CI gate (TS packages) (2e5c8da)
- **polish:** implement prime-sdf TS, add cross-language parity tests, fill coverage gaps (fc6b105)
- full coverage pass — edge cases, WASM gaps, overflow fix (98bbc1d)
- update pnpm lockfile for new packages (fbea8c4)
- gitignore THESIS.md — local only, not ready to publish (701da3e)
- remove stage-* TypeScript packages from prime workspace (fc168b4)
- remove stage-* crate dirs from prime workspace (444f84f)
- temporal assembly vocabulary, workspace tsconfig + pnpm setup (95760c8)
- roadmap, prime-diffusion + prime-dynamics stubs, remove form packages (47600b4)
- initial scaffold — workspace, all crate stubs, TS packages (3003184)

### CI

- trigger CI after retarget to dev (7f08ab5)
- add GitHub Actions workflow — Rust + TypeScript (75e010f)
