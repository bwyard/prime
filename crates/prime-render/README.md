# prime-render

Pure sample-level audio scan loop — fold a stateless step function over N audio samples. The proof that a song is a pure function of time.

Part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

- `render` — fold a mono step function over a sample buffer
- `render_stereo` — fold a stereo step function over an interleaved buffer
- `render_fold` — fold with an accumulator (collect events, gather analysis data)
- `samples` — the same loop as an iterator, for filling audio buffers block by block without allocating

## Usage

```rust
use prime_render::render;

const SAMPLE_RATE: u32 = 48_000;

// Step function: (state, seconds) -> (sample, next state). The state here is the phase of a sine.
let step = |phase: f32, _seconds: f64| {
    let sample = (phase * std::f32::consts::TAU).sin();
    (sample, (phase + 440.0 / SAMPLE_RATE as f32).fract())
};

let buffer = render(0.0, SAMPLE_RATE, 480, step);
assert_eq!(buffer.len(), 480);
assert!(buffer[0] == 0.0 && buffer[1] > 0.0);
```

## Design

No audio thread, no callbacks, no mutation. The render loop is a pure fold — same initial state always produces the same buffer. Useful for offline rendering, testing, and proving that audio synthesis is deterministic.

## License

MIT
