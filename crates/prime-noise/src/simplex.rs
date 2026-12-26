//! Simplex noise: slopes on a grid of triangles.

use crate::gradient::{grad_dot, grad_dot_3d, gradient, gradient_3d};
use crate::hash::{cell, hash_2d, hash_3d};

// Skew / unskew constants (computed from known surds to avoid precision lint).
// F2 = (sqrt(3) - 1) / 2
const SIMPLEX_F2: f32 = 0.366_025_4; // (sqrt(3)-1)/2

// G2 = (3 - sqrt(3)) / 6
const SIMPLEX_G2: f32 = 0.211_324_87; // (3-sqrt(3))/6

// F3 = 1/3
const SIMPLEX_F3: f32 = 1.0 / 3.0;

// G3 = 1/6
const SIMPLEX_G3: f32 = 1.0 / 6.0;

/// Simplex noise at a 2-D point.
///
/// Uses triangular (simplex) instead of square lattice cells — no directional
/// artifacts and fewer corners to evaluate (3 vs. 4) compared to Perlin.
///
/// # Math
///
/// ```text
/// Skew (x,y) into a square lattice, locate the triangle (simplex) containing
/// the point, evaluate radial-falloff gradient contributions from the 3 corners,
/// scale so the result is approximately in [-1, 1].
/// ```
///
/// # Arguments
/// * `x`, `y` — coordinates (any finite `f32`)
///
/// # Returns
/// Approximately in [-1, 1]. Not clamped.
///
/// # Edge cases
/// * Returns 0.0 at the origin.
///
/// # Example
/// ```rust
/// use prime_noise::simplex_2d;
/// let v = simplex_2d(0.5, 0.5);
/// assert!(v >= -1.1 && v <= 1.1);
/// ```
#[must_use]
pub fn simplex_2d(x: f32, y: f32) -> f32 {
    let s = (x + y) * SIMPLEX_F2;
    let i = cell(x + s);
    let j = cell(y + s);

    let t = (i + j) as f32 * SIMPLEX_G2;
    let x0 = x - (i as f32 - t);
    let y0 = y - (j as f32 - t);

    // Which triangle?
    let (i1, j1) = if x0 > y0 {
        (1_i32, 0_i32)
    } else {
        (0_i32, 1_i32)
    };

    let x1 = x0 - i1 as f32 + SIMPLEX_G2;
    let y1 = y0 - j1 as f32 + SIMPLEX_G2;
    let x2 = x0 - 1.0 + 2.0 * SIMPLEX_G2;
    let y2 = y0 - 1.0 + 2.0 * SIMPLEX_G2;

    let contrib = |xi: i32, yi: i32, dx: f32, dy: f32| -> f32 {
        let t = 0.5 - dx * dx - dy * dy;
        if t < 0.0 {
            0.0
        } else {
            let t2 = t * t;
            t2 * t2 * grad_dot(gradient(hash_2d(xi, yi)), dx, dy)
        }
    };

    70.0 * (contrib(i, j, x0, y0) + contrib(i + i1, j + j1, x1, y1) + contrib(i + 1, j + 1, x2, y2))
}

/// Simplex noise at a 3-D point.
///
/// Evaluates 4 tetrahedral corners instead of 8 cubic corners, reducing
/// the per-sample cost compared to 3-D Perlin while eliminating grid artifacts.
///
/// # Math
///
/// ```text
/// Skew (x,y,z) into a cubic lattice via F3=1/3 factor.
/// Locate which tetrahedron (simplex) contains the point.
/// Sum radial-falloff gradient contributions from the 4 corners.
/// Scale to approximately [-1, 1].
/// ```
///
/// # Arguments
/// * `x`, `y`, `z` — coordinates (any finite `f32`)
///
/// # Returns
/// Approximately in [-1, 1]. Not clamped.
///
/// # Example
/// ```rust
/// use prime_noise::simplex_3d;
/// let v = simplex_3d(0.5, 0.5, 0.5);
/// assert!(v >= -1.1 && v <= 1.1);
/// ```
#[must_use]
pub fn simplex_3d(x: f32, y: f32, z: f32) -> f32 {
    let s = (x + y + z) * SIMPLEX_F3;
    let i = cell(x + s);
    let j = cell(y + s);
    let k = cell(z + s);

    let t = (i + j + k) as f32 * SIMPLEX_G3;
    let x0 = x - (i as f32 - t);
    let y0 = y - (j as f32 - t);
    let z0 = z - (k as f32 - t);

    // Which tetrahedron?
    let (i1, j1, k1, i2, j2, k2) = if x0 >= y0 {
        if y0 >= z0 {
            (1, 0, 0, 1, 1, 0)
        } else if x0 >= z0 {
            (1, 0, 0, 1, 0, 1)
        } else {
            (0, 0, 1, 1, 0, 1)
        }
    } else if y0 < z0 {
        (0, 0, 1, 0, 1, 1)
    } else if x0 < z0 {
        (0, 1, 0, 0, 1, 1)
    } else {
        (0, 1, 0, 1, 1, 0)
    };

    let x1 = x0 - i1 as f32 + SIMPLEX_G3;
    let y1 = y0 - j1 as f32 + SIMPLEX_G3;
    let z1 = z0 - k1 as f32 + SIMPLEX_G3;
    let x2 = x0 - i2 as f32 + 2.0 * SIMPLEX_G3;
    let y2 = y0 - j2 as f32 + 2.0 * SIMPLEX_G3;
    let z2 = z0 - k2 as f32 + 2.0 * SIMPLEX_G3;
    let x3 = x0 - 1.0 + 3.0 * SIMPLEX_G3;
    let y3 = y0 - 1.0 + 3.0 * SIMPLEX_G3;
    let z3 = z0 - 1.0 + 3.0 * SIMPLEX_G3;

    let contrib = |xi: i32, yi: i32, zi: i32, dx: f32, dy: f32, dz: f32| -> f32 {
        let t = 0.6 - dx * dx - dy * dy - dz * dz;
        if t < 0.0 {
            0.0
        } else {
            let t2 = t * t;
            t2 * t2 * grad_dot_3d(gradient_3d(hash_3d(xi, yi, zi)), dx, dy, dz)
        }
    };

    32.0 * (contrib(i, j, k, x0, y0, z0)
        + contrib(i + i1, j + j1, k + k1, x1, y1, z1)
        + contrib(i + i2, j + j2, k + k2, x2, y2, z2)
        + contrib(i + 1, j + 1, k + 1, x3, y3, z3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simplex_2d_range() {
        for (x, y) in [(0.5, 0.5), (1.2, 3.4), (-2.1, 0.7), (100.0, 200.0)] {
            let v = simplex_2d(x, y);
            assert!((-1.1..=1.1).contains(&v), "simplex_2d({x},{y})={v}");
        }
    }

    #[test]
    fn simplex_2d_deterministic() {
        let a = simplex_2d(1.1, 2.2);
        let b = simplex_2d(1.1, 2.2);
        assert_eq!(a, b);
    }

    #[test]
    fn simplex_2d_different_coords_differ() {
        assert_ne!(simplex_2d(0.3, 0.7), simplex_2d(0.7, 0.3));
    }

    #[test]
    fn simplex_3d_range() {
        for (x, y, z) in [(0.5, 0.5, 0.5), (1.2, 3.4, 2.1), (-2.1, 0.7, 1.3)] {
            let v = simplex_3d(x, y, z);
            assert!((-1.1..=1.1).contains(&v), "simplex_3d({x},{y},{z})={v}");
        }
    }

    #[test]
    fn simplex_3d_deterministic() {
        let a = simplex_3d(1.1, 2.2, 3.3);
        let b = simplex_3d(1.1, 2.2, 3.3);
        assert_eq!(a, b);
    }

    #[test]
    fn simplex_3d_different_coords_differ() {
        assert_ne!(simplex_3d(0.3, 0.7, 0.2), simplex_3d(0.7, 0.3, 0.2));
    }

    #[test]
    fn simplex_2d_zero_input_finite() {
        assert!(simplex_2d(0.0, 0.0).is_finite());
    }

    #[test]
    fn simplex_3d_large_inputs_finite() {
        assert!(simplex_3d(1e6, 1e6, 1e6).is_finite());
    }
}
