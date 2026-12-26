# prime-voronoi

Voronoi and Delaunay geometry — nearest-cell queries, F1/F2 distances, Lloyd relaxation, and Bowyer-Watson triangulation.

Part of the [prime](https://github.com/bwyard/prime) math ecosystem.

## What's inside

- `voronoi_nearest_2d` — find nearest seed and distance for a query point
- `voronoi_f1_f2_2d` — F1 (nearest) and F2 (second-nearest) distances for cellular noise
- `lloyd_relax_step_2d` — one step of Lloyd relaxation (centroidal Voronoi)
- `delaunay_2d` — Delaunay triangulation, returns triangle indices

## Usage

```rust
use prime_voronoi::{delaunay_2d, lloyd_relax_step_2d, voronoi_nearest_2d};

let seeds = [(0.0, 0.0), (1.0, 0.5), (0.5, 1.0)];

// Nearest cell
let (cell, distance) = voronoi_nearest_2d((0.4, 0.4), &seeds).unwrap();
assert_eq!(cell, 0);

// Delaunay triangulation: three indices into the points per triangle
assert_eq!(delaunay_2d(&seeds).len(), 1);

// Centroidal relaxation: each seed moves to the middle of the samples nearest to it
let samples: Vec<(f32, f32)> = (0..100)
    .map(|i| ((i % 10) as f32 / 9.0, (i / 10) as f32 / 9.0))
    .collect();
let relaxed = lloyd_relax_step_2d(&seeds, &samples);
assert_eq!(relaxed.len(), seeds.len());
```

## License

MIT
