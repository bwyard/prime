//! Layers of noise, each finer and quieter.

use crate::{perlin_2d, perlin_3d};

/// Fractional Brownian Motion: layered octaves of Perlin noise.
///
/// # Math
///
/// ```text
/// result = Σ_{i=0}^{octaves-1} amplitude_i * perlin_2d(x * frequency_i, y * frequency_i)
///
/// where:
///   frequency_0   = 1.0
///   amplitude_0   = 1.0
///   frequency_i   = frequency_{i-1} * lacunarity
///   amplitude_i   = amplitude_{i-1} * gain
/// ```
///
/// The sum is computed by folding over the octave range — no mutable loop variable.
///
/// # Arguments
/// * `x`          — horizontal coordinate
/// * `y`          — vertical coordinate
/// * `octaves`    — number of noise layers (0 returns 0.0; typical range 1–8)
/// * `lacunarity` — frequency multiplier per octave (typically 2.0)
/// * `gain`       — amplitude multiplier per octave (typically 0.5)
///
/// # Returns
/// Sum of all octave contributions. With `lacunarity=2.0` and `gain=0.5` (geometric series)
/// the theoretical maximum amplitude is `1 * (1 - 0.5^octaves) / (1 - 0.5)` ≈ 2.0 for
/// large `octaves`. The actual range depends on parameters and is not clamped.
///
/// # Edge cases
/// * `octaves = 0` → returns 0.0.
/// * `gain = 0.0` → only the first octave contributes (if octaves > 0).
/// * `lacunarity = 1.0` → all octaves sample the same frequency; result is
///   `perlin_2d(x, y) * geometric_sum(gain, octaves)`.
///
/// # Example
/// ```rust
/// use prime_noise::fbm_2d;
/// let v = fbm_2d(0.3, 0.7, 6, 2.0, 0.5);
/// // Range is roughly [-2, 2] for standard params
/// assert!(v.abs() < 3.0);
/// ```
#[must_use]
pub fn fbm_2d(x: f32, y: f32, octaves: u32, lacunarity: f32, gain: f32) -> f32 {
    // Fold over octave indices: state = (accumulated_value, frequency, amplitude)
    let (value, _, _) = (0..octaves).fold((0.0_f32, 1.0_f32, 1.0_f32), |(acc, freq, amp), _| {
        let contribution = amp * perlin_2d(x * freq, y * freq);
        (acc + contribution, freq * lacunarity, amp * gain)
    });
    value
}

/// Fractional Brownian Motion over 3-D Perlin noise.
///
/// # Math
///
/// ```text
/// result = Σ_{i=0}^{octaves-1} amplitude_i * perlin_3d(x*freq_i, y*freq_i, z*freq_i)
/// ```
///
/// # Arguments
/// * `x`, `y`, `z` — coordinates
/// * `octaves`     — number of noise layers (0 returns 0.0)
/// * `lacunarity`  — frequency multiplier per octave (typically 2.0)
/// * `gain`        — amplitude multiplier per octave (typically 0.5)
///
/// # Returns
/// Sum of octave contributions. Not clamped.
///
/// # Example
/// ```rust
/// use prime_noise::fbm_3d;
/// let v = fbm_3d(0.3, 0.7, 0.2, 6, 2.0, 0.5);
/// assert!(v.abs() < 3.0);
/// ```
#[must_use]
pub fn fbm_3d(x: f32, y: f32, z: f32, octaves: u32, lacunarity: f32, gain: f32) -> f32 {
    let (value, _, _) = (0..octaves).fold((0.0_f32, 1.0_f32, 1.0_f32), |(acc, freq, amp), _| {
        (
            acc + amp * perlin_3d(x * freq, y * freq, z * freq),
            freq * lacunarity,
            amp * gain,
        )
    });
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPSILON;

    #[test]
    fn fbm_zero_octaves_returns_zero() {
        let v = fbm_2d(1.0, 2.0, 0, 2.0, 0.5);
        assert_eq!(v, 0.0, "fbm with 0 octaves must return 0");
    }

    #[test]
    fn fbm_one_octave_equals_perlin() {
        let x = 0.4;
        let y = 0.8;
        let fbm_val = fbm_2d(x, y, 1, 2.0, 0.5);
        let perlin_val = perlin_2d(x, y);
        assert!(
            (fbm_val - perlin_val).abs() < EPSILON,
            "fbm with 1 octave should equal perlin: fbm={fbm_val}, perlin={perlin_val}"
        );
    }

    #[test]
    fn fbm_deterministic() {
        let a = fbm_2d(0.5, 0.5, 6, 2.0, 0.5);
        let b = fbm_2d(0.5, 0.5, 6, 2.0, 0.5);
        assert_eq!(a, b, "fbm_2d must be deterministic");
    }

    #[test]
    fn fbm_standard_params_bounded() {
        // With lacunarity=2.0 and gain=0.5 the geometric series sums to < 2.0
        for (x, y) in [(0.1, 0.2), (5.5, 3.3), (-1.0, -2.0)] {
            let v = fbm_2d(x, y, 8, 2.0, 0.5);
            assert!(
                v.abs() < 3.0,
                "fbm_2d({x},{y},8,2.0,0.5) = {v} suspiciously large"
            );
        }
    }

    #[test]
    fn fbm_increases_with_octaves() {
        // More octaves generally add detail, so the absolute value should differ
        // from the single-octave result for typical coordinates.
        let x = 0.3;
        let y = 0.7;
        let one = fbm_2d(x, y, 1, 2.0, 0.5);
        let six = fbm_2d(x, y, 6, 2.0, 0.5);
        assert_ne!(one, six, "adding octaves should change the result");
    }

    #[test]
    fn fbm_3d_zero_octaves_returns_zero() {
        assert_eq!(fbm_3d(1.0, 2.0, 3.0, 0, 2.0, 0.5), 0.0);
    }

    #[test]
    fn fbm_3d_one_octave_equals_perlin() {
        let v_fbm = fbm_3d(0.4, 0.8, 0.2, 1, 2.0, 0.5);
        let v_perlin = perlin_3d(0.4, 0.8, 0.2);
        assert!((v_fbm - v_perlin).abs() < EPSILON);
    }

    #[test]
    fn fbm_3d_deterministic() {
        let a = fbm_3d(0.5, 0.5, 0.5, 6, 2.0, 0.5);
        let b = fbm_3d(0.5, 0.5, 0.5, 6, 2.0, 0.5);
        assert_eq!(a, b);
    }

    #[test]
    fn fbm_3d_bounded() {
        let v = fbm_3d(0.3, 0.7, 0.2, 8, 2.0, 0.5);
        assert!(v.abs() < 3.0, "fbm_3d={v}");
    }

    #[test]
    fn fbm_2d_zero_octaves_returns_zero() {
        assert_eq!(fbm_2d(0.5, 0.5, 0, 2.0, 0.5), 0.0);
    }

    #[test]
    fn fbm_3d_zero_octaves_returns_zero_edge() {
        assert_eq!(fbm_3d(0.5, 0.5, 0.5, 0, 2.0, 0.5), 0.0);
    }
}
