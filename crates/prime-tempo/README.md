# prime-tempo

Musical time. Converts between beats, seconds, samples, ticks and bars, for one tempo.

Part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

- `beats_to_seconds` / `seconds_to_beats`
- `samples_per_beat` / `beats_to_samples` / `samples_to_beats`
- `beats_to_ticks` / `beats_to_nearest_tick` / `ticks_to_beats` — for any number of ticks per beat
- `bar_and_beat` / `beats_at` — the place inside a bar, and back

Nothing is rounded unless the name says so. Positions below 0 work, for a count-in. Nothing allocates.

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

## License

MIT
