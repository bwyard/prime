# prime-spatial

Spatial queries — ray casting, AABB operations, and frustum culling. Pure functions for collision detection and visibility testing.

Part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

- `ray_aabb` / `ray_sphere` / `ray_plane` — ray intersection tests
- `aabb_overlaps` / `aabb_contains` / `aabb_union` / `aabb_closest_point` — AABB operations
- `frustum_cull_sphere` / `frustum_cull_aabb` — frustum visibility tests

## Usage

```rust
use prime_spatial::{aabb_overlaps, frustum_cull_sphere, ray_sphere};

// Ray-sphere intersection — returns the distance to the hit, if any
let hit = ray_sphere((0.0, 0.0, -5.0), (0.0, 0.0, 1.0), (0.0, 0.0, 0.0), 1.0);
assert_eq!(hit, Some(4.0));

// AABB overlap test: smallest and largest corner of each box
assert!(aabb_overlaps(
    (0.0, 0.0, 0.0), (2.0, 2.0, 2.0),
    (1.0, 1.0, 1.0), (3.0, 3.0, 3.0),
));

// Frustum culling: true means the sphere is outside and can be skipped.
// Each plane is (normal, distance) with the normal pointing inward. These six make a cube.
let planes = [
    (1.0, 0.0, 0.0, 1.0),
    (-1.0, 0.0, 0.0, 1.0),
    (0.0, 1.0, 0.0, 1.0),
    (0.0, -1.0, 0.0, 1.0),
    (0.0, 0.0, 1.0, 1.0),
    (0.0, 0.0, -1.0, 1.0),
];
assert!(frustum_cull_sphere(&planes, (5.0, 0.0, 0.0), 0.5));
assert!(!frustum_cull_sphere(&planes, (0.0, 0.0, 0.0), 0.5));
```

## License

MIT
