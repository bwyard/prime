# prime-tempo

Musical time. Converts between beats, seconds, samples, ticks and bars, for one tempo, and finds what a pattern of steps plays at a position.

Part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

- `beats_to_seconds` / `seconds_to_beats`
- `samples_per_beat` / `beats_to_samples` / `samples_to_beats`
- `beats_to_ticks` / `beats_to_nearest_tick` / `ticks_to_beats` — for any number of ticks per beat
- `ticks_to_bpm` — the tempo of ticks that came at these times, such as those of a MIDI clock
- `bar_and_beat` / `beats_at` — the place inside a bar, and back
- `euclidean_hit` — whether a step has a hit, with hits spread as evenly as whole steps allow (Euclidean rhythm)
- `rotate_step` — the step of a pattern that starts later
- `ratchet` / `ratchet_position` — equal repeats inside a step, and back
- `swing` / `unswing` — the first step of every pair longer or shorter than the second, and back
- `loop_position` — the place inside a loop that starts anywhere

Nothing is rounded unless the name says so. Positions below 0 work, for a count-in. Nothing allocates.

The functions for steps and loops never panic. For a loop without steps, a step without repeats, or a number that is not one, they give `NaN` or `false`.

## Usage

```rust
use prime_tempo::{bar_and_beat, beats_to_samples, beats_to_ticks, samples_to_beats};

// Where the third beat starts at 120 BPM and 48 kHz
assert_eq!(beats_to_samples(2.0, 120.0, 48_000.0), 48_000.0);

// Bar 2, one and a half beats in. Both count from 0
assert_eq!(bar_and_beat(9.5, 4.0), (2.0, 1.5));

// The ticks that fall in the second block of 6,000 samples
let from = beats_to_ticks(samples_to_beats(6_000.0, 120.0, 48_000.0), 24.0).ceil();
let to = beats_to_ticks(samples_to_beats(12_000.0, 120.0, 48_000.0), 24.0).ceil();
assert_eq!((from, to), (6.0, 12.0));
```

A pattern is a question about a position, so nothing is built and nothing is kept:

```rust
use prime_tempo::{euclidean_hit, loop_position, ratchet, swing, unswing};

// Five hits in eight steps, two steps earlier
let hits = (0..8_i32).filter(|&step| euclidean_hit(step.into(), 5.0, 8.0, -2.0));
assert_eq!(hits.collect::<Vec<_>>(), [0, 2, 3, 5, 6]);

// Step 3 is late when the first step of a pair takes 5/8 of it
assert_eq!(swing(3.0, 0.625), 3.25);

// The other way: what plays at a moment. Take the swing out, then ask for the place in the loop and in the step
let position = loop_position(unswing(19.25, 0.625), 0.0, 16.0);
assert_eq!(position, 3.0);
assert_eq!(ratchet(position + 0.625, 2.0), (1.0, 0.25));
```

## License

MIT
