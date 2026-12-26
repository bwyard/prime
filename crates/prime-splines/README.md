# prime-splines

Spline math — Bezier (quadratic, cubic), Hermite, Catmull-Rom, B-spline, slerp, arc length, and uniform-speed parameterization. Scalar and 3D variants.

Part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

- `bezier_quadratic` / `bezier_cubic` — Bezier curves (scalar + 3D)
- `hermite` / `hermite_3d` — Hermite interpolation with tangents
- `catmull_rom` / `catmull_rom_3d` — smooth pass-through splines
- `b_spline_cubic` / `b_spline_cubic_3d` — B-spline curves
- `slerp` — spherical linear interpolation for rotations
- `bezier_cubic_arc_length` — arc length approximation
- `bezier_cubic_t_at_length` — uniform-speed parameterization

## Usage

```rust
use prime_splines::{bezier_cubic_t_at_length_3d, catmull_rom_3d, slerp};

let (p0, p1) = ((0.0, 0.0, 0.0), (1.0, 0.0, 0.0));
let (p2, p3) = ((2.0, 0.0, 0.0), (3.0, 0.0, 0.0));

// Smooth path through control points: from p1 to p2
let position = catmull_rom_3d(0.0, p0, p1, p2, p3);
assert_eq!(position, p1);

// Halfway between two rotations, as quaternions (x, y, z, w): none, and a half turn around z
let (_, _, z, w) = slerp(0.5, (0.0, 0.0, 0.0, 1.0), (0.0, 0.0, 1.0, 0.0));
assert!((z - w).abs() < 1e-6);

// Move at constant speed along a bezier: where is half of its length of 3?
let (steps, iterations) = (64, 20);
let t = bezier_cubic_t_at_length_3d(p0, p1, p2, p3, 1.5, steps, iterations);
assert!((t - 0.5).abs() < 0.01);
```

## License

MIT
