# @prime/prime-tempo

Musical time. Converts between beats, seconds, samples, ticks and bars, for one tempo.

The TypeScript version of the Rust crate [prime-tempo](../../crates/prime-tempo/README.md), part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

- `beatsToSeconds` / `secondsToBeats`
- `samplesPerBeat` / `beatsToSamples` / `samplesToBeats`
- `beatsToTicks` / `beatsToNearestTick` / `ticksToBeats` — for any number of ticks per beat
- `barAndBeat` / `beatsAt` — the place inside a bar, and back

Nothing is rounded unless the name says so. Positions below 0 work, for a count-in.

## Usage

```ts
import { barAndBeat, beatsToSamples, beatsToTicks, samplesToBeats } from '@prime/prime-tempo'

// Where the third beat starts at 120 BPM and 48 kHz
beatsToSamples(2, 120, 48_000) // 48_000

// Bar 2, one and a half beats in. Both count from 0
barAndBeat(9.5, 4) // [2, 1.5]

// The ticks that fall in the second block of 6,000 samples
const from = Math.ceil(beatsToTicks(samplesToBeats(6_000, 120, 48_000), 24)) // 6
const to = Math.ceil(beatsToTicks(samplesToBeats(12_000, 120, 48_000), 24)) // 12
```

## Precision

Both versions count with 64 bits, and the tests compare them bit for bit. A zero can be `-0` where it is in Rust, for
example `barAndBeat(-4, 4)`: `===` sees no difference, `Object.is` does.

## License

MIT
