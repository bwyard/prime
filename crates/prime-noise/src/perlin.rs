//! Perlin noise: a slope at each corner, blended.

use crate::gradient::{grad_dot, grad_dot_3d, gradient, gradient_3d};
use crate::hash::{cell, hash_2d, hash_3d, lerp, smoothstep};

/// Classic Perlin gradient noise at a 2-D point.
///
/// # Math
///
/// ```text
/// Given continuous point (x, y):
///   xi = floor(x),  yi = floor(y)
///   fx = fract(x),  fy = fract(y)
///   tx = smoothstep(fx),  ty = smoothstep(fy)
///
///   For each of the four lattice corners (xi+dx, yi+dy), dx,dy ∈ {0,1}:
///     g = gradient(hash_2d(xi+dx, yi+dy))
///     n  = dot(g, (fx-dx, fy-dy))
///
///   result = bilinear_lerp(n00, n10, n01, n11, tx, ty)
/// ```
///
/// The gradient dot products produce values in approximately [-√2/2, √2/2] ≈ [-0.707, 0.707]
/// before blending, so the output is approximately in [-1, 1] but exact bounds are not
/// guaranteed.
///
/// # Arguments
/// * `x` — horizontal coordinate (any finite `f32`)
/// * `y` — vertical coordinate (any finite `f32`)
///
/// # Returns
/// A value approximately in [-1, 1]. Not clamped.
///
/// # Edge cases
/// * At exact integer lattice points all offset components are 0, so all four dot
///   products are 0 and the function returns 0.0.
/// * All coordinates beyond ±2³¹ share the last lattice cell, so nothing changes there any more.
///
/// # Example
/// ```rust
/// use prime_noise::perlin_2d;
/// let v = perlin_2d(0.5, 0.5);
/// assert!(v >= -1.0 && v <= 1.0);
///
/// // Returns exactly 0 at integer lattice points
/// assert_eq!(perlin_2d(2.0, 3.0), 0.0);
/// ```
#[must_use]
pub fn perlin_2d(x: f32, y: f32) -> f32 {
    let xi = cell(x);
    let yi = cell(y);
    let fx = x - x.floor();
    let fy = y - y.floor();

    let tx = smoothstep(fx);
    let ty = smoothstep(fy);

    let g00 = gradient(hash_2d(xi, yi));
    let g10 = gradient(hash_2d(xi.wrapping_add(1), yi));
    let g01 = gradient(hash_2d(xi, yi.wrapping_add(1)));
    let g11 = gradient(hash_2d(xi.wrapping_add(1), yi.wrapping_add(1)));

    let n00 = grad_dot(g00, fx, fy);
    let n10 = grad_dot(g10, fx - 1.0, fy);
    let n01 = grad_dot(g01, fx, fy - 1.0);
    let n11 = grad_dot(g11, fx - 1.0, fy - 1.0);

    let bottom = lerp(n00, n10, tx);
    let top = lerp(n01, n11, tx);
    lerp(bottom, top, ty)
}

/// Classic Perlin gradient noise at a 3-D point.
///
/// # Math
///
/// ```text
/// 8-corner trilinear blend of gradient dot products.
/// result ∈ approximately [-1, 1] (exact bounds not guaranteed).
/// At integer lattice points: result = 0.
/// ```
///
/// # Arguments
/// * `x`, `y`, `z` — coordinates (any finite `f32`)
///
/// # Returns
/// Approximately in [-1, 1]. Not clamped.
///
/// # Edge cases
/// * At integer lattice points all offsets are 0, so all gradient dot products
///   are 0 and the result is 0.0.
///
/// # Example
/// ```rust
/// use prime_noise::perlin_3d;
/// let v = perlin_3d(0.5, 0.5, 0.5);
/// assert!(v >= -1.5 && v <= 1.5);
/// assert_eq!(perlin_3d(1.0, 2.0, 3.0), 0.0);
/// ```
#[must_use]
pub fn perlin_3d(x: f32, y: f32, z: f32) -> f32 {
    let xi = cell(x);
    let yi = cell(y);
    let zi = cell(z);
    let fx = x - x.floor();
    let fy = y - y.floor();
    let fz = z - z.floor();

    let tx = smoothstep(fx);
    let ty = smoothstep(fy);
    let tz = smoothstep(fz);

    let xi1 = xi.wrapping_add(1);
    let yi1 = yi.wrapping_add(1);
    let zi1 = zi.wrapping_add(1);

    let g000 = gradient_3d(hash_3d(xi, yi, zi));
    let g100 = gradient_3d(hash_3d(xi1, yi, zi));
    let g010 = gradient_3d(hash_3d(xi, yi1, zi));
    let g110 = gradient_3d(hash_3d(xi1, yi1, zi));
    let g001 = gradient_3d(hash_3d(xi, yi, zi1));
    let g101 = gradient_3d(hash_3d(xi1, yi, zi1));
    let g011 = gradient_3d(hash_3d(xi, yi1, zi1));
    let g111 = gradient_3d(hash_3d(xi1, yi1, zi1));

    let n000 = grad_dot_3d(g000, fx, fy, fz);
    let n100 = grad_dot_3d(g100, fx - 1.0, fy, fz);
    let n010 = grad_dot_3d(g010, fx, fy - 1.0, fz);
    let n110 = grad_dot_3d(g110, fx - 1.0, fy - 1.0, fz);
    let n001 = grad_dot_3d(g001, fx, fy, fz - 1.0);
    let n101 = grad_dot_3d(g101, fx - 1.0, fy, fz - 1.0);
    let n011 = grad_dot_3d(g011, fx, fy - 1.0, fz - 1.0);
    let n111 = grad_dot_3d(g111, fx - 1.0, fy - 1.0, fz - 1.0);

    let bot = lerp(lerp(n000, n100, tx), lerp(n010, n110, tx), ty);
    let top = lerp(lerp(n001, n101, tx), lerp(n011, n111, tx), ty);
    lerp(bot, top, tz)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn perlin_range_approx() {
        let points = [
            (0.5, 0.5),
            (1.234, 5.678),
            (-3.1, 2.9),
            (10.0, 20.0),
            (0.1, 0.9),
        ];
        for (x, y) in points {
            let v = perlin_2d(x, y);
            assert!(
                (-1.5..=1.5).contains(&v),
                "perlin_2d({x}, {y}) = {v} wildly out of range"
            );
        }
    }

    #[test]
    fn perlin_deterministic() {
        let a = perlin_2d(1.1, 2.2);
        let b = perlin_2d(1.1, 2.2);
        assert_eq!(a, b, "perlin_2d must be deterministic");
    }

    #[test]
    fn perlin_zero_at_integer_lattice() {
        // At exact integer lattice points all offset components are 0, so all
        // gradient dot products are 0 and the result is 0.
        for (xi, yi) in [(0, 0), (1, 2), (-3, 5), (10, -4)] {
            let v = perlin_2d(xi as f32, yi as f32);
            assert!(v.abs() < EPSILON, "perlin_2d({xi}, {yi}) = {v}, expected 0");
        }
    }

    #[test]
    fn perlin_different_coords_differ() {
        let a = perlin_2d(0.3, 0.7);
        let b = perlin_2d(0.7, 0.3);
        // These are almost certainly different; symmetry of the hash makes equality
        // astronomically unlikely.
        assert_ne!(a, b);
    }

    #[test]
    fn perlin_3d_range_approx() {
        for (x, y, z) in [(0.5, 0.5, 0.5), (1.234, 5.678, 2.3), (-3.1, 2.9, 0.7)] {
            let v = perlin_3d(x, y, z);
            assert!((-1.5..=1.5).contains(&v), "perlin_3d({x},{y},{z})={v}");
        }
    }

    #[test]
    fn perlin_3d_deterministic() {
        let a = perlin_3d(1.1, 2.2, 3.3);
        let b = perlin_3d(1.1, 2.2, 3.3);
        assert_eq!(a, b);
    }

    #[test]
    fn perlin_3d_zero_at_integer_lattice() {
        for (x, y, z) in [(0, 0, 0), (1, 2, 3), (-1, 4, -2)] {
            let v = perlin_3d(x as f32, y as f32, z as f32);
            assert!(v.abs() < EPSILON, "perlin_3d({x},{y},{z})={v}");
        }
    }

    #[test]
    fn perlin_3d_different_coords_differ() {
        assert_ne!(perlin_3d(0.3, 0.7, 0.5), perlin_3d(0.7, 0.3, 0.5));
    }

    #[test]
    fn perlin_2d_negative_inputs_finite() {
        assert!(perlin_2d(-100.0, -200.0).is_finite());
    }

    #[test]
    fn perlin_3d_large_inputs_finite() {
        assert!(perlin_3d(1e8, 1e8, 1e8).is_finite());
    }
}
