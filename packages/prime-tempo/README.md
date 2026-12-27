# @prime/prime-tempo

Musical time. Converts between beats, seconds, samples, ticks and bars, for one tempo, and finds what a pattern of steps plays at a position.

The TypeScript version of the Rust crate [prime-tempo](../../crates/prime-tempo/README.md), part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

- `beatsToSeconds` / `secondsToBeats`
- `samplesPerBeat` / `beatsToSamples` / `samplesToBeats`
- `beatsToTicks` / `beatsToNearestTick` / `ticksToBeats` — for any number of ticks per beat
- `barAndBeat` / `beatsAt` — the place inside a bar, and back
- `euclideanHit` — whether a step has a hit, with hits spread as evenly as whole steps allow (Euclidean rhythm)
- `rotateStep` — the step of a pattern that starts later
- `ratchet` / `ratchetPosition` — equal repeats inside a step, and back
- `swing` / `unswing` — the first step of every pair longer or shorter than the second, and back
- `loopPosition` — the place inside a loop that starts anywhere

Nothing is rounded unless the name says so. Positions below 0 work, for a count-in.

The functions for steps and loops give `NaN` or `false` for a loop without steps, a step without repeats, or a number that is not one.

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

A pattern is a question about a position, so nothing is built and nothing is kept:

```ts
import { euclideanHit, loopPosition, ratchet, swing, unswing } from '@prime/prime-tempo'

// Five hits in eight steps, two steps earlier
[0, 1, 2, 3, 4, 5, 6, 7].filter(step => euclideanHit(step, 5, 8, -2)) // [0, 2, 3, 5, 6]

// Step 3 is late when the first step of a pair takes 5/8 of it
swing(3, 0.625) // 3.25

// The other way: what plays at a moment. Take the swing out, then ask for the place in the loop and in the step
const position = loopPosition(unswing(19.25, 0.625), 0, 16) // 3
ratchet(position + 0.625, 2) // [1, 0.25]
```

## Precision

Both versions count with 64 bits, and the tests compare them bit for bit.

## License

MIT
