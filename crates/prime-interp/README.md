# prime-interp

Interpolation, easing, and remapping. Lerp, smoothstep, and a full easing function library — quad through elastic.

Part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

- `lerp` / `lerp_clamped` / `inv_lerp` — linear interpolation
- `remap` — map a value from one range to another
- `step_toward` — a step in a straight line that never goes past its target and arrives exactly
- `smoothstep` / `smootherstep` — Hermite interpolation
- `repeat` / `pingpong` — wrapping and bouncing ranges
- Easing functions: `ease_in/out/in_out` × quad, cubic, quart, quint, sine, expo, circ, back, elastic, bounce

## Usage

```rust
use prime_interp::{ease_out_cubic, lerp, remap, smoothstep};

// Linear interpolation
assert_eq!(lerp(0.0, 10.0, 0.5), 5.0);

// Remap from one range to another
assert_eq!(remap(0.5, 0.0, 1.0, 100.0, 200.0), 150.0);

// Eased animation progress: ahead of 0.3, because it starts fast
assert!(ease_out_cubic(0.3) > 0.3);

// Smooth threshold between 0.2 and 0.8
let alpha = smoothstep(0.2, 0.8, 0.5);
assert!((alpha - 0.5).abs() < 1e-6);
```

## License

MIT
