# prime-sdf

Signed distance functions — 2D and 3D primitives, boolean CSG operations, smooth blending, and domain transforms.

Part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

**2D primitives:** `circle`, `box_2d`, `rounded_box`, `capsule_2d`, `line_segment`, `triangle`, `ring`

**3D primitives:** `sphere`, `box_3d`, `capsule_3d`, `cylinder`, `torus`

**Boolean ops:** `union`, `intersection`, `subtract`, `xor`

**Smooth ops:** `smooth_union`, `smooth_intersection`, `smooth_subtract`

**Domain transforms:** `translate`, `rotate_2d`, `scale`, `repeat`, `mirror_x`, `mirror_y`, `elongate`

## Usage

```rust
use glam::{Vec2, Vec3};
use prime_sdf::{box_3d, repeat, smooth_union, sphere};

// Distance from a point to a sphere
let p = Vec3::new(1.0, 0.0, 0.0);
assert_eq!(sphere(p, Vec3::ZERO, 0.5), 0.5);

// CSG: smoothly blend two shapes
let d_sphere = sphere(p, Vec3::ZERO, 0.5);
let d_box = box_3d(p, Vec3::new(1.0, 1.0, 0.0), Vec3::splat(0.3));
let blended = smooth_union(d_sphere, d_box, 0.1);
assert!(blended <= d_sphere.min(d_box));

// Repeated tiling: every 2 units is the same place
let tiled = repeat(Vec2::new(4.5, 0.0), Vec2::splat(2.0));
assert_eq!(tiled, Vec2::new(0.5, 0.0));
```

## License

MIT
