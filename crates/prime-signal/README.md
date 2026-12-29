# prime-signal

Signal processing for game feel and animation. Smoothdamp, springs, low/high-pass filters, and deadzone shaping — all pure functions that return new state.

Part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

- `smoothdamp` / `smoothdamp_vec2` / `smoothdamp_vec3` — Unity-style smooth follow
- `spring` / `spring_vec2` / `spring_vec3` — spring-damper simulation
- `low_pass` / `high_pass` — first-order filters
- `low_pass_coefficient` / `low_pass_step` — the low-pass with its coefficient worked out once
- `low_pass_delay` — how many samples the low-pass delays a tone, to keep a string with that filter in tune
- `svf_step` — resonant low-pass, band-pass and high-pass in one step
- `ladder_step` — four-stage ladder low-pass with 12 and 24 dB outputs, which sings by itself from resonance 1
- `ladder_tuning` / `ladder_tuned_step` — the same, with the cutoff worked out once for many samples
- `transistor_ladder_step` / `transistor_ladder_tuned_step` — the same low-pass with a bend in each stage, so loud sounds get more overtones
- `diode_ladder_step` — the ladder of an acid bass, whose stages pull at each other, which also sings from resonance 1
- `diode_ladder_tuning` / `diode_ladder_tuned_step` — the same, with the cutoff worked out once
- `ring_step` — a tone that is struck and dies away, as one of the many in a bell
- `ring_tuning` / `ring_tuned_step` — the same, with its pitch and length worked out once
- `fade_factor` — what is left after some time of a sound that takes so many seconds to fade by 60 dB
- `db_to_gain` — decibels to the factor that makes a sound that much louder or softer
- `delay_read` — read a ring of samples at a delay between two samples
- `fold_step` / `soft_limit` — wave folder and soft limit
- `deadzone` — input deadzone with curve shaping

## Usage

```rust
use prime_signal::{smoothdamp, spring};

let (target, dt) = (10.0, 1.0 / 60.0);

// Smooth-follow a target value — returns (position, velocity)
let (position, velocity) = smoothdamp(0.0, target, 0.0, 0.3, dt);
assert!(position > 0.0 && position < target);

// Spring physics — returns (position, velocity)
let (stiffness, damping) = (120.0, 14.0);
let (position, velocity) = spring(0.0, 0.0, target, stiffness, damping, dt);
assert!(velocity > 0.0);
```

## Design

No `&mut` in public signatures. Every function takes current state and returns the next state as a tuple. Thread state forward explicitly between frames.

## License

MIT
