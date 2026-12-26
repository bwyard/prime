//! Value noise: a number at each corner, blended.

use crate::hash::{cell, hash_2d, hash_3d, lerp, smoothstep};

/// Smooth value noise at a 2-D point.
///
/// # Math
///
/// ```text
/// Given continuous point (x, y):
///   xi = floor(x),  yi = floor(y)
///   fx = fract(x),  fy = fract(y)
///   tx = smoothstep(fx),  ty = smoothstep(fy)
///
///   v00 = hash_2d(xi,   yi  )
///   v10 = hash_2d(xi+1, yi  )
///   v01 = hash_2d(xi,   yi+1)
///   v11 = hash_2d(xi+1, yi+1)
///
///   result = lerp(lerp(v00, v10, tx), lerp(v01, v11, tx), ty)
/// ```
///
/// # Arguments
/// * `x` — horizontal coordinate (any finite `f32`)
/// * `y` — vertical coordinate (any finite `f32`)
///
/// # Returns
/// A value in [0, 1].
///
/// # Edge cases
/// * At exact integer lattice points `fx = 0`, so the result equals `hash_2d(xi, yi)`.
/// * All coordinates beyond ±2³¹ share the last lattice cell, so nothing changes there any more.
///
/// # Example
/// ```rust
/// use prime_noise::value_noise_2d;
/// let v = value_noise_2d(1.5, 2.3);
/// assert!(v >= 0.0 && v <= 1.0);
/// ```
#[must_use]
pub fn value_noise_2d(x: f32, y: f32) -> f32 {
    let xi = cell(x);
    let yi = cell(y);
    let fx = x - x.floor();
    let fy = y - y.floor();

    let tx = smoothstep(fx);
    let ty = smoothstep(fy);

    let v00 = hash_2d(xi, yi);
    let v10 = hash_2d(xi.wrapping_add(1), yi);
    let v01 = hash_2d(xi, yi.wrapping_add(1));
    let v11 = hash_2d(xi.wrapping_add(1), yi.wrapping_add(1));

    let bottom = lerp(v00, v10, tx);
    let top = lerp(v01, v11, tx);
    lerp(bottom, top, ty)
}

/// Smooth value noise at a 3-D point.
///
/// # Math
///
/// ```text
/// xi = floor(x), yi = floor(y), zi = floor(z)
/// fx = fract(x), fy = fract(y), fz = fract(z)
/// tx = smoothstep(fx), ty = smoothstep(fy), tz = smoothstep(fz)
///
/// Trilinear interpolation over the 8 lattice corners.
/// result ∈ [0, 1]
/// ```
///
/// # Arguments
/// * `x` — x coordinate (any finite `f32`)
/// * `y` — y coordinate (any finite `f32`)
/// * `z` — z coordinate (any finite `f32`)
///
/// # Returns
/// A value in [0, 1].
///
/// # Example
/// ```rust
/// use prime_noise::value_noise_3d;
/// let v = value_noise_3d(1.5, 2.3, 0.7);
/// assert!(v >= 0.0 && v <= 1.0);
/// ```
#[must_use]
pub fn value_noise_3d(x: f32, y: f32, z: f32) -> f32 {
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

    let v000 = hash_3d(xi, yi, zi);
    let v100 = hash_3d(xi1, yi, zi);
    let v010 = hash_3d(xi, yi1, zi);
    let v110 = hash_3d(xi1, yi1, zi);
    let v001 = hash_3d(xi, yi, zi1);
    let v101 = hash_3d(xi1, yi, zi1);
    let v011 = hash_3d(xi, yi1, zi1);
    let v111 = hash_3d(xi1, yi1, zi1);

    let bot = lerp(lerp(v000, v100, tx), lerp(v010, v110, tx), ty);
    let top = lerp(lerp(v001, v101, tx), lerp(v011, v111, tx), ty);
    lerp(bot, top, tz)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn value_noise_range() {
        let points = [
            (0.0, 0.0),
            (0.5, 0.5),
            (1.234, 5.678),
            (-3.1, 2.9),
            (100.0, 200.0),
            (0.999, 0.001),
        ];
        for (x, y) in points {
            let v = value_noise_2d(x, y);
            assert!(
                (0.0..=1.0).contains(&v),
                "value_noise_2d({x}, {y}) = {v} out of [0,1]"
            );
        }
    }

    #[test]
    fn value_noise_deterministic() {
        let a = value_noise_2d(3.15, 2.71);
        let b = value_noise_2d(3.15, 2.71);
        assert_eq!(a, b, "value_noise_2d must be deterministic");
    }

    #[test]
    fn value_noise_at_integer_lattice() {
        // At integer coordinates fx=0, fy=0, so smoothstep(0)=0 → result = hash_2d(xi, yi).
        let v = value_noise_2d(2.0, 3.0);
        let expected = hash_2d(2, 3);
        assert!(
            (v - expected).abs() < EPSILON,
            "at lattice point got {v}, expected {expected}"
        );
    }

    #[test]
    fn value_noise_different_coords_differ() {
        let a = value_noise_2d(0.5, 0.5);
        let b = value_noise_2d(1.5, 0.5);
        assert_ne!(
            a, b,
            "distinct coordinates should (almost certainly) differ"
        );
    }

    #[test]
    fn value_noise_3d_range() {
        for (x, y, z) in [(0.5, 0.5, 0.5), (1.234, 5.678, 2.345), (-3.1, 2.9, 1.1)] {
            let v = value_noise_3d(x, y, z);
            assert!((0.0..=1.0).contains(&v), "value_noise_3d({x},{y},{z})={v}");
        }
    }

    #[test]
    fn value_noise_3d_deterministic() {
        let a = value_noise_3d(1.1, 2.2, 3.3);
        let b = value_noise_3d(1.1, 2.2, 3.3);
        assert_eq!(a, b);
    }

    #[test]
    fn value_noise_3d_at_integer_lattice() {
        let v = value_noise_3d(2.0, 3.0, 4.0);
        let expected = hash_3d(2, 3, 4);
        assert!((v - expected).abs() < EPSILON, "v={v}, expected={expected}");
    }

    #[test]
    fn value_noise_3d_different_coords_differ() {
        assert_ne!(value_noise_3d(0.5, 0.5, 0.5), value_noise_3d(1.5, 0.5, 0.5));
    }

    #[test]
    fn value_noise_2d_large_inputs_finite() {
        assert!(value_noise_2d(1e10, 1e10).is_finite());
    }

    #[test]
    fn value_noise_3d_negative_inputs_finite() {
        assert!(value_noise_3d(-50.0, -50.0, -50.0).is_finite());
    }
}
