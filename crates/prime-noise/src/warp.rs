//! Noise at a place that other noise has moved.

use crate::{fbm_2d, fbm_3d};

/// Domain-warped FBM in 2-D.
///
/// Samples two independent FBM fields as a warp vector, then samples a third
/// FBM at the warped position. Produces swirling, turbulent shapes with rich
/// self-similar structure not achievable by plain FBM.
///
/// # Math
///
/// ```text
/// warp_x = fbm_2d(x + 0.0, y + 0.0, ...)
/// warp_y = fbm_2d(x + 5.2, y + 1.3, ...)   ← offset breaks correlation
/// result = fbm_2d(x + warp_scale * warp_x,
///                 y + warp_scale * warp_y, ...)
/// ```
///
/// # Arguments
/// * `x`, `y`      — input coordinates
/// * `octaves`     — FBM octave count
/// * `lacunarity`  — frequency multiplier per octave
/// * `gain`        — amplitude multiplier per octave
/// * `warp_scale`  — how far the domain is displaced (typically 1.0–2.0)
///
/// # Returns
/// An FBM-range value (not clamped).
///
/// # Example
/// ```rust
/// use prime_noise::domain_warp_2d;
/// let v = domain_warp_2d(0.3, 0.7, 6, 2.0, 0.5, 1.0);
/// assert!(v.abs() < 4.0);
/// ```
#[must_use]
pub fn domain_warp_2d(
    x: f32,
    y: f32,
    octaves: u32,
    lacunarity: f32,
    gain: f32,
    warp_scale: f32,
) -> f32 {
    let wx = fbm_2d(x, y, octaves, lacunarity, gain);
    let wy = fbm_2d(x + 5.2, y + 1.3, octaves, lacunarity, gain);
    fbm_2d(
        x + warp_scale * wx,
        y + warp_scale * wy,
        octaves,
        lacunarity,
        gain,
    )
}

/// Domain-warped FBM in 3-D.
///
/// Three independent FBM fields are sampled as a warp vector (with offsets to
/// break correlation), then a fourth FBM is evaluated at the warped position.
///
/// # Math
///
/// ```text
/// wx = fbm_3d(x+0.0, y+0.0, z+0.0, ...)
/// wy = fbm_3d(x+5.2, y+1.3, z+2.7, ...)
/// wz = fbm_3d(x+3.1, y+7.4, z+0.9, ...)
/// result = fbm_3d(x + warp_scale*wx, y + warp_scale*wy, z + warp_scale*wz, ...)
/// ```
///
/// # Arguments
/// * `x`, `y`, `z` — input coordinates
/// * `octaves`     — FBM octave count
/// * `lacunarity`  — frequency multiplier per octave
/// * `gain`        — amplitude multiplier per octave
/// * `warp_scale`  — domain displacement magnitude
///
/// # Returns
/// An FBM-range value (not clamped).
///
/// # Example
/// ```rust
/// use prime_noise::domain_warp_3d;
/// let v = domain_warp_3d(0.3, 0.7, 0.2, 4, 2.0, 0.5, 1.0);
/// assert!(v.abs() < 4.0);
/// ```
#[must_use]
pub fn domain_warp_3d(
    x: f32,
    y: f32,
    z: f32,
    octaves: u32,
    lacunarity: f32,
    gain: f32,
    warp_scale: f32,
) -> f32 {
    let wx = fbm_3d(x, y, z, octaves, lacunarity, gain);
    let wy = fbm_3d(x + 5.2, y + 1.3, z + 2.7, octaves, lacunarity, gain);
    let wz = fbm_3d(x + 3.1, y + 7.4, z + 0.9, octaves, lacunarity, gain);
    fbm_3d(
        x + warp_scale * wx,
        y + warp_scale * wy,
        z + warp_scale * wz,
        octaves,
        lacunarity,
        gain,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domain_warp_2d_deterministic() {
        let a = domain_warp_2d(0.3, 0.7, 4, 2.0, 0.5, 1.0);
        let b = domain_warp_2d(0.3, 0.7, 4, 2.0, 0.5, 1.0);
        assert_eq!(a, b);
    }

    #[test]
    fn domain_warp_2d_differs_from_plain_fbm() {
        let warped = domain_warp_2d(0.3, 0.7, 4, 2.0, 0.5, 1.0);
        let plain = fbm_2d(0.3, 0.7, 4, 2.0, 0.5);
        assert_ne!(warped, plain);
    }

    #[test]
    fn domain_warp_2d_bounded() {
        let v = domain_warp_2d(0.3, 0.7, 6, 2.0, 0.5, 1.0);
        assert!(v.abs() < 4.0, "domain_warp_2d={v}");
    }

    #[test]
    fn domain_warp_3d_deterministic() {
        let a = domain_warp_3d(0.3, 0.7, 0.2, 4, 2.0, 0.5, 1.0);
        let b = domain_warp_3d(0.3, 0.7, 0.2, 4, 2.0, 0.5, 1.0);
        assert_eq!(a, b);
    }

    #[test]
    fn domain_warp_3d_differs_from_plain_fbm() {
        let warped = domain_warp_3d(0.3, 0.7, 0.2, 4, 2.0, 0.5, 1.0);
        let plain = fbm_3d(0.3, 0.7, 0.2, 4, 2.0, 0.5);
        assert_ne!(warped, plain);
    }

    #[test]
    fn domain_warp_3d_bounded() {
        let v = domain_warp_3d(0.3, 0.7, 0.2, 4, 2.0, 0.5, 1.0);
        assert!(v.abs() < 4.0, "domain_warp_3d={v}");
    }
}
