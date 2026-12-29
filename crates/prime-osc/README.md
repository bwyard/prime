# prime-osc

Oscillators and envelopes — LFO waveforms, stateless phase stepping, and ADSR envelope simulation.

Part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

- `lfo_sine` / `lfo_cosine` / `lfo_triangle` / `lfo_sawtooth` / `lfo_square` — LFO shapes from a phase value
- `osc_step` — advance phase by one sample, returns `(sample, next_phase)`
- `saw_step` / `pulse_step` / `triangle_step` — band-limited sawtooth, pulse and triangle for audio rates
- `centered_pulse_step` — the pulse around 0, so that a width that moves does not thump
- `jump_rounding` — round off a jump of any height in a wave of your own
- `sync_saw_step` / `sync_pulse_step` — the same waves, started again by a second oscillator (hard sync)
- `note_to_freq` / `freq_to_note` — note numbers to frequencies and back, fractions included
- `semitones_to_ratio` — how many times higher a sound gets when it goes up by so many semitones
- `adsr_step` — ADSR envelope simulation, returns `(level, next_state)`
- `adsr_curve_step` — the same with a decay and release that fall fast and then level out
- `adsr_level` — how loud an envelope is, from its state
- `adsr_restart` — start a note again from the level it has, without a click
- `exp_curve` / `glide` — an exponential approach, and a pitch moving by equal intervals
- `AdsrParams` / `AdsrState` / `AdsrStage` — envelope state types

## Usage

```rust
use prime_osc::{AdsrParams, AdsrState, adsr_step, lfo_sine, osc_step};

// LFO — sample at the current phase, and the phase for the next sample
let (sample, next_phase) = osc_step(0.25, 2.0, 48_000.0, lfo_sine);
assert!((sample - 1.0).abs() < 1e-6);
assert!(next_phase > 0.25);

// ADSR envelope — thread state forward per sample
let params = AdsrParams { attack: 0.01, decay: 0.1, sustain: 0.7, release: 0.3 };
let gate = true;
let (level, state) = adsr_step(AdsrState::IDLE, &params, gate, 1.0 / 48_000.0);
let (next_level, state) = adsr_step(state, &params, gate, 1.0 / 48_000.0);
assert!(next_level > level);
```

## Design

Phase and envelope state are explicit return values — no mutation, no hidden counters.

## License

MIT
