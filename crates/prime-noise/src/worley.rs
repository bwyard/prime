//! Worley noise: how far the nearest point is.

use crate::hash::{cell, hash_2d_seeded};

/// Worley (cellular) noise at a 2-D point.
///
/// # Math
///
/// ```text
/// Given continuous point (x, y):
///   cell = (floor(x), floor(y))
///
///   For each of the 9 neighbouring cells (cell + (dx, dy)), dx,dy ∈ {-1, 0, 1}:
///     fx_cell = hash_2d_seeded(cell.x+dx, cell.y+dy, seed)         — feature x offset in [0,1]
///     fy_cell = hash_2d_seeded(cell.x+dx, cell.y+dy, seed + 1)     — feature y offset in [0,1]
///     feature = (cell.x+dx + fx_cell, cell.y+dy + fy_cell)
///     dist    = euclidean_distance((x, y), feature)
///
///   result = min(dist) over all 9 cells, clamped to [0, 1]
/// ```
///
/// Searching 9 cells guarantees the nearest feature point is always found, because a
/// feature point at distance > √2 from the query point cannot be the nearest.
///
/// # Arguments
/// * `x`    — horizontal coordinate (any finite `f32`)
/// * `y`    — vertical coordinate (any finite `f32`)
/// * `seed` — unsigned 32-bit seed; different seeds give independent feature fields.
///   Seeds `seed` and `seed+1` are used internally for x and y offsets.
///
/// # Returns
/// Distance to the nearest feature point, in [0, 1] (clamped).
/// The maximum possible distance before clamping is approximately √2 ≈ 1.414.
///
/// # Edge cases
/// * At exact integer lattice corners the nearest feature may be very close (distance → 0).
/// * `seed = u32::MAX` internally wraps to `seed.wrapping_add(1)` for the y-axis hash
///   — still deterministic.
///
/// # Example
/// ```rust
/// use prime_noise::worley_2d;
/// let d = worley_2d(0.5, 0.5, 42);
/// assert!(d >= 0.0 && d <= 1.0);
/// ```
#[must_use]
pub fn worley_2d(x: f32, y: f32, seed: u32) -> f32 {
    let xi = cell(x);
    let yi = cell(y);

    // Fold over the 9 neighbouring cells to find the minimum distance.
    // Offsets: dx ∈ {-1, 0, 1}, dy ∈ {-1, 0, 1} → 9 combinations.
    let min_dist = [
        (-1_i32, -1_i32),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 0),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ]
    .iter()
    .fold(f32::MAX, |min_so_far, &(dx, dy)| {
        let cx = xi + dx;
        let cy = yi + dy;

        // Two independent hashes for x and y offsets within the cell.
        let fx = hash_2d_seeded(cx, cy, seed);
        let fy = hash_2d_seeded(cx, cy, seed.wrapping_add(1));

        let feat_x = cx as f32 + fx;
        let feat_y = cy as f32 + fy;

        let ddx = x - feat_x;
        let ddy = y - feat_y;
        let dist = (ddx * ddx + ddy * ddy).sqrt();

        if dist < min_so_far { dist } else { min_so_far }
    });

    min_dist.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worley_range() {
        let points = [
            (0.0, 0.0),
            (0.5, 0.5),
            (3.15, 2.71),
            (-1.5, 4.2),
            (100.0, 200.0),
        ];
        for (x, y) in points {
            let d = worley_2d(x, y, 42);
            assert!(
                (0.0..=1.0).contains(&d),
                "worley_2d({x},{y},42) = {d} out of [0,1]"
            );
        }
    }

    #[test]
    fn worley_deterministic() {
        let a = worley_2d(1.23, 4.56, 99);
        let b = worley_2d(1.23, 4.56, 99);
        assert_eq!(a, b, "worley_2d must be deterministic");
    }

    #[test]
    fn worley_different_seeds_differ() {
        let a = worley_2d(0.5, 0.5, 0);
        let b = worley_2d(0.5, 0.5, 1);
        assert_ne!(
            a, b,
            "different seeds should produce different feature fields"
        );
    }

    #[test]
    fn worley_non_negative() {
        // Distance is always non-negative; clamping to [0,1] keeps it so.
        let v = worley_2d(0.0, 0.0, 0);
        assert!(v >= 0.0);
    }
}
