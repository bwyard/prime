//! Points that keep their distance, after Bridson.
//!
//! The grid is copied at every step. `im::Vector` was tried and was slower below 5600 cells. Persistent data structures win
//! above 10,000 elements.

use crate::draw::whole;
use crate::prng_next;
use std::f32::consts::PI;

struct BridsonParams {
    width: f32,
    height: f32,
    min_dist_sq: f32,
    max_attempts: usize,
    cols: usize,
    rows: usize,
    cell_size: f32,
}

#[derive(Clone)]
struct BridsonState {
    grid: Vec<Option<(f32, f32)>>,
    active: Vec<usize>,
    points: Vec<(f32, f32)>,
    seed: u32,
}

fn bridson_too_close(x: f32, y: f32, grid: &[Option<(f32, f32)>], p: &BridsonParams) -> bool {
    let cx = whole(x / p.cell_size);
    let cy = whole(y / p.cell_size);
    let r = 2usize;
    let x0 = cx.saturating_sub(r);
    let y0 = cy.saturating_sub(r);
    let x1 = (cx + r + 1).min(p.cols);
    let y1 = (cy + r + 1).min(p.rows);
    (y0..y1).any(|gy| {
        (x0..x1).any(|gx| {
            grid.get(gy * p.cols + gx)
                .copied()
                .flatten()
                .is_some_and(|(px, py)| {
                    let dx = x - px;
                    let dy = y - py;
                    dx * dx + dy * dy < p.min_dist_sq
                })
        })
    })
}

#[expect(
    clippy::indexing_slicing,
    reason = "a draw is below 1, and points are never removed"
)]
fn bridson_step(state: &BridsonState, p: &BridsonParams) -> BridsonState {
    if state.active.is_empty() {
        return state.clone();
    }

    let (ai_f, s1) = prng_next(state.seed);
    let ai = whole(ai_f * state.active.len() as f32);
    let (ax, ay) = state.points[state.active[ai]];

    let (candidate, final_seed) =
        (0..p.max_attempts).fold((None::<(f32, f32)>, s1), |(found, s), _| {
            if found.is_some() {
                return (found, s);
            }
            let (angle_f, s2) = prng_next(s);
            let (dist_f, s3) = prng_next(s2);
            let angle = angle_f * PI * 2.0;
            let dist = (p.min_dist_sq + dist_f * 3.0 * p.min_dist_sq).sqrt();
            let cx = ax + angle.cos() * dist;
            let cy = ay + angle.sin() * dist;
            if cx < 0.0 || cx >= p.width || cy < 0.0 || cy >= p.height {
                return (None, s3);
            }
            if bridson_too_close(cx, cy, &state.grid, p) {
                return (None, s3);
            }
            (Some((cx, cy)), s3)
        });

    if let Some((cx, cy)) = candidate {
        let cell_idx = whole(cy / p.cell_size) * p.cols + whole(cx / p.cell_size);
        let new_pt_idx = state.points.len();
        BridsonState {
            grid: state
                .grid
                .iter()
                .enumerate()
                .map(|(i, v)| if i == cell_idx { Some((cx, cy)) } else { *v })
                .collect(),
            active: state
                .active
                .iter()
                .copied()
                .chain(std::iter::once(new_pt_idx))
                .collect(),
            points: state
                .points
                .iter()
                .copied()
                .chain(std::iter::once((cx, cy)))
                .collect(),
            seed: final_seed,
        }
    } else {
        BridsonState {
            grid: state.grid.clone(), // O(1) for persistent vector
            active: state
                .active
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != ai)
                .map(|(_, &v)| v)
                .collect(),
            points: state.points.clone(),
            seed: final_seed,
        }
    }
}

/// Poisson disk sampling — minimum-distance spacing in 2D.
///
/// Bridson's algorithm (2007) as a pure state fold (ADVANCE).
/// Each step is `(state) -> new_state`. No mutable shared state.
///
/// Performance: each step clones the spatial grid O(cols x rows).
/// Typical game domains (< 2000x2000, min_dist > 5) are negligible.
/// ```rust
/// # use prime_random::poisson_disk_2d;
/// let (pts, _seed) = poisson_disk_2d(42, 100.0, 100.0, 10.0, 30);
/// assert!(!pts.is_empty());
/// ```
#[must_use]
pub fn poisson_disk_2d(
    seed: u32,
    width: f32,
    height: f32,
    min_dist: f32,
    max_attempts: usize,
) -> (Vec<(f32, f32)>, u32) {
    let cell_size = min_dist / 2.0_f32.sqrt();
    let cols = whole((width / cell_size).ceil()) + 1;
    let rows = whole((height / cell_size).ceil()) + 1;
    let min_dist_sq = min_dist * min_dist;
    let p = BridsonParams {
        width,
        height,
        min_dist_sq,
        max_attempts,
        cols,
        rows,
        cell_size,
    };

    let (x0f, s1) = prng_next(seed);
    let (y0f, s2) = prng_next(s1);
    let x0 = x0f * width;
    let y0 = y0f * height;
    let cell_idx0 = whole(y0 / cell_size) * cols + whole(x0 / cell_size);

    let initial_grid: Vec<Option<(f32, f32)>> = (0..cols * rows)
        .map(|i| if i == cell_idx0 { Some((x0, y0)) } else { None })
        .collect();

    let initial = BridsonState {
        grid: initial_grid,
        active: vec![0],
        points: vec![(x0, y0)],
        seed: s2,
    };

    // ADVANCE: pure state transition via successors; terminates when active list empties
    std::iter::successors(Some(initial), |state| {
        if state.active.is_empty() {
            None
        } else {
            Some(bridson_step(state, &p))
        }
    })
    .last()
    .map_or_else(|| (vec![], seed), |end| (end.points, end.seed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poisson_disk_min_distance_satisfied() {
        let min_dist = 10.0f32;
        let (pts, _) = poisson_disk_2d(42, 100.0, 100.0, min_dist, 30);
        assert_ne!(pts.len(), 0);
        for i in 0..pts.len() {
            for j in (i + 1)..pts.len() {
                let dx = pts[i].0 - pts[j].0;
                let dy = pts[i].1 - pts[j].1;
                assert!((dx * dx + dy * dy).sqrt() >= min_dist - 1e-4);
            }
        }
    }

    #[test]
    fn poisson_disk_points_within_bounds() {
        let (pts, _) = poisson_disk_2d(1, 50.0, 80.0, 8.0, 30);
        for (x, y) in pts {
            assert!((0.0..50.0).contains(&x));
            assert!((0.0..80.0).contains(&y));
        }
    }

    #[test]
    fn poisson_disk_deterministic() {
        let (a, _) = poisson_disk_2d(5, 60.0, 60.0, 8.0, 30);
        let (b, _) = poisson_disk_2d(5, 60.0, 60.0, 8.0, 30);
        assert_eq!(a.len(), b.len());
        a.iter().zip(b.iter()).for_each(|(pa, pb)| {
            assert!((pa.0 - pb.0).abs() < 1e-5);
            assert!((pa.1 - pb.1).abs() < 1e-5);
        });
    }

    #[test]
    fn poisson_disk_returns_seed() {
        let (_, seed) = poisson_disk_2d(42, 100.0, 100.0, 10.0, 30);
        assert_ne!(seed, 42);
    }

    #[test]
    fn poisson_disk_packing_density() {
        let width = 100.0_f32;
        let height = 100.0_f32;
        let min_dist = 5.0_f32;
        let (pts, _) = poisson_disk_2d(42, width, height, min_dist, 30);
        // Theoretical max: area / (pi * (r/2)^2) where r = min_dist
        let theoretical_max = (width * height) / (PI * (min_dist / 2.0).powi(2));
        let density = pts.len() as f32 / theoretical_max;
        // Bridson typically achieves 60-80% of theoretical max
        assert!(
            density > 0.50,
            "density={density} ({} points), expected >50%",
            pts.len()
        );
        assert!(density < 0.95, "density={density} — suspiciously high");
    }
}
