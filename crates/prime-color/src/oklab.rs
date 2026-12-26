//! Oklab, in which equal steps look equal. By Björn Ottosson, 2020: <https://bottosson.github.io/posts/oklab/>.
//!
//! No patents. The matrices are those of that post.

use crate::{linear_to_srgb, srgb_to_linear};

/// sRGB (linear) → LMS matrix (M1).
///
/// Rows are [l_coef, m_coef, s_coef] per output channel.
const M1: [[f32; 3]; 3] = [
    [0.412_221_470_8, 0.536_332_536_3, 0.051_445_992_9],
    [0.211_903_498_2, 0.680_699_545_1, 0.107_396_956_6],
    [0.088_302_461_9, 0.281_718_837_6, 0.629_978_700_5],
];

/// LMS^(1/3) → Lab matrix (M2).
const M2: [[f32; 3]; 3] = [
    [0.210_454_255_3, 0.793_617_785_0, -0.004_072_046_8],
    [1.977_998_495_1, -2.428_592_205_0, 0.450_593_709_9],
    [0.025_904_037_1, 0.782_771_766_2, -0.808_675_766_0],
];

/// Lab → LMS^(1/3) matrix (M2 inverse).
const M2_INV: [[f32; 3]; 3] = [
    [1.0, 0.396_337_777_4, 0.215_803_757_3],
    [1.0, -0.105_561_345_8, -0.063_854_172_8],
    [1.0, -0.089_484_177_5, -1.291_485_548_0],
];

/// LMS → sRGB (linear) matrix (M1 inverse).
const M1_INV: [[f32; 3]; 3] = [
    [4.076_741_662_1, -3.307_711_591_3, 0.230_969_929_2],
    [-1.268_438_004_6, 2.609_757_401_1, -0.341_319_396_5],
    [-0.004_196_086_3, -0.703_418_614_7, 1.707_614_701_0],
];

/// Applies a 3×3 matrix to a column vector [x, y, z].
#[inline]
fn mat3_mul(m: &[[f32; 3]; 3], x: f32, y: f32, z: f32) -> (f32, f32, f32) {
    (
        m[0][0] * x + m[0][1] * y + m[0][2] * z,
        m[1][0] * x + m[1][1] * y + m[1][2] * z,
        m[2][0] * x + m[2][1] * y + m[2][2] * z,
    )
}

/// Signed cube root — preserves sign for negative values.
#[inline]
fn cbrt(x: f32) -> f32 {
    x.abs().powf(1.0 / 3.0).copysign(x)
}

/// Converts an sRGB color to Oklab.
///
/// # Math
///   1. Gamma-decode sRGB to linear RGB (per `srgb_to_linear`).
///   2. Multiply by M1 to get approximate LMS cone responses.
///   3. Apply cube root: l' = cbrt(l), m' = cbrt(m), s' = cbrt(s).
///   4. Multiply by M2 to get perceptual Lab coordinates.
///
/// # Arguments
/// * `r` - red component in sRGB, `[0, 1]`
/// * `g` - green component in sRGB, `[0, 1]`
/// * `b` - blue component in sRGB, `[0, 1]`
///
/// # Returns
/// `(L, a, b)` in Oklab:
/// * `L` ∈ `[0, 1]` — lightness
/// * `a` ∈ `[-0.5, 0.5]` approximately — green↔red axis
/// * `b` ∈ `[-0.5, 0.5]` approximately — blue↔yellow axis
///
/// # Edge cases
/// * Pure black `(0, 0, 0)` → `(0, 0, 0)`
/// * Pure white `(1, 1, 1)` → `(1, 0, 0)` (approximately)
/// * Out-of-gamut sRGB inputs produce valid but extrapolated Lab values.
///
/// # Example
/// ```rust
/// let (l, a, b) = prime_color::srgb_to_oklab(1.0, 0.0, 0.0);
/// // Red in Oklab: L ≈ 0.6280, a ≈ 0.2247, b ≈ 0.1260
/// assert!((l - 0.6280).abs() < 1e-3);
/// ```
#[must_use]
pub fn srgb_to_oklab(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    // Step 1: gamma decode
    let (lr, lg, lb) = srgb_to_linear(r, g, b);

    // Step 2: linear RGB → LMS
    let (l, m, s) = mat3_mul(&M1, lr, lg, lb);

    // Step 3: cube root
    let (l_, m_, s_) = (cbrt(l), cbrt(m), cbrt(s));

    // Step 4: LMS^(1/3) → Lab
    mat3_mul(&M2, l_, m_, s_)
}

/// Converts an Oklab color back to sRGB.
///
/// # Math
///   1. Multiply by M2_INV to get LMS^(1/3).
///   2. Cube: l = l'^3, m = m'^3, s = s'^3.
///   3. Multiply by M1_INV to get linear RGB.
///   4. Gamma-encode to sRGB (per `linear_to_srgb`).
///   5. Clamp all components to `[0, 1]`.
///
/// # Arguments
/// * `l` - Oklab lightness, `[0, 1]`
/// * `a` - Oklab a axis (green↔red)
/// * `b` - Oklab b axis (blue↔yellow)
///
/// # Returns
/// sRGB tuple `(r, g, b)`, each clamped to `[0, 1]`.
///
/// # Edge cases
/// * Out-of-gamut Oklab values are clamped to displayable sRGB.
/// * `(0, 0, 0)` → `(0, 0, 0)`
/// * `(1, 0, 0)` → approximately `(1, 1, 1)`
///
/// # Example
/// ```rust
/// let (r, g, b) = prime_color::oklab_to_srgb(0.6280, 0.2247, 0.1260);
/// assert!((r - 1.0).abs() < 1e-2); // approximately red
/// assert!(g < 0.1);
/// assert!(b < 0.1);
/// ```
#[must_use]
pub fn oklab_to_srgb(l: f32, a: f32, b: f32) -> (f32, f32, f32) {
    // Step 1: Lab → LMS^(1/3)
    let (l_, m_, s_) = mat3_mul(&M2_INV, l, a, b);

    // Step 2: cube
    let (lc, mc, sc) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);

    // Step 3: LMS → linear RGB
    let (lr, lg, lb) = mat3_mul(&M1_INV, lc, mc, sc);

    // Step 4: gamma encode
    let (r, g, bv) = linear_to_srgb(lr, lg, lb);

    // Step 5: clamp to [0, 1]
    (r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), bv.clamp(0.0, 1.0))
}

/// Linearly interpolates two values.
#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Mixes two sRGB colors in Oklab space for perceptually uniform blending.
///
/// # Math
///   1. Convert `(r0, g0, b0)` and `(r1, g1, b1)` to Oklab.
///   2. Lerp each Lab component: L = lerp(L0, L1, t), a = lerp(a0, a1, t), b = lerp(b0, b1, t).
///   3. Convert blended Lab back to sRGB (clamped to `[0, 1]`).
///
///   lerp(a, b, t) = a + (b - a) * t
///
/// # Arguments
/// * `r0, g0, b0` - first color in sRGB, `[0, 1]`
/// * `r1, g1, b1` - second color in sRGB, `[0, 1]`
/// * `t` - blend factor; `0.0` returns the first color, `1.0` returns the second
///
/// # Returns
/// Blended color in sRGB, `(r, g, b)` clamped to `[0, 1]`.
///
/// # Edge cases
/// * `t = 0.0` → returns first color (approximately; subject to round-trip rounding)
/// * `t = 1.0` → returns second color (approximately)
/// * `t` outside `[0, 1]` extrapolates; output is still clamped.
///
/// # Example
/// ```rust
/// // Midpoint between red and blue
/// let (r, g, b) = prime_color::oklab_mix(1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.5);
/// // Should be a perceptually even purple, not the flat sRGB average
/// assert!(r > 0.0 && b > 0.0);
/// ```
#[must_use]
pub fn oklab_mix(r0: f32, g0: f32, b0: f32, r1: f32, g1: f32, b1: f32, t: f32) -> (f32, f32, f32) {
    let (l0, a0, bv0) = srgb_to_oklab(r0, g0, b0);
    let (l1, a1, bv1) = srgb_to_oklab(r1, g1, b1);

    let l = lerp(l0, l1, t);
    let a = lerp(a0, a1, t);
    let b = lerp(bv0, bv1, t);

    oklab_to_srgb(l, a, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{EPS, approx_eq, tuple_approx_eq};

    #[test]
    fn oklab_roundtrip_red() {
        let original = (1.0_f32, 0.0_f32, 0.0_f32);
        let lab = srgb_to_oklab(original.0, original.1, original.2);
        let back = oklab_to_srgb(lab.0, lab.1, lab.2);
        assert!(
            tuple_approx_eq(back, original),
            "round-trip red failed: {back:?}"
        );
    }

    #[test]
    fn oklab_roundtrip_green() {
        let original = (0.0_f32, 1.0_f32, 0.0_f32);
        let lab = srgb_to_oklab(original.0, original.1, original.2);
        let back = oklab_to_srgb(lab.0, lab.1, lab.2);
        assert!(
            tuple_approx_eq(back, original),
            "round-trip green failed: {back:?}"
        );
    }

    #[test]
    fn oklab_roundtrip_blue() {
        let original = (0.0_f32, 0.0_f32, 1.0_f32);
        let lab = srgb_to_oklab(original.0, original.1, original.2);
        let back = oklab_to_srgb(lab.0, lab.1, lab.2);
        assert!(
            tuple_approx_eq(back, original),
            "round-trip blue failed: {back:?}"
        );
    }

    #[test]
    fn oklab_roundtrip_black() {
        let lab = srgb_to_oklab(0.0, 0.0, 0.0);
        let back = oklab_to_srgb(lab.0, lab.1, lab.2);
        assert!(tuple_approx_eq(back, (0.0, 0.0, 0.0)), "{back:?}");
    }

    #[test]
    fn oklab_roundtrip_white() {
        let lab = srgb_to_oklab(1.0, 1.0, 1.0);
        let back = oklab_to_srgb(lab.0, lab.1, lab.2);
        assert!(tuple_approx_eq(back, (1.0, 1.0, 1.0)), "{back:?}");
    }

    #[test]
    fn oklab_roundtrip_arbitrary() {
        let original = (0.3_f32, 0.6_f32, 0.9_f32);
        let lab = srgb_to_oklab(original.0, original.1, original.2);
        let back = oklab_to_srgb(lab.0, lab.1, lab.2);
        assert!(
            tuple_approx_eq(back, original),
            "round-trip arbitrary failed: {back:?}"
        );
    }

    #[test]
    fn oklab_known_red() {
        // sRGB red → Oklab reference values from bottosson.github.io
        let (l, a, b) = srgb_to_oklab(1.0, 0.0, 0.0);
        assert!((l - 0.6280).abs() < 1e-3, "L={l}");
        assert!((a - 0.2247).abs() < 1e-3, "a={a}");
        assert!((b - 0.1260).abs() < 1e-3, "b={b}");
    }

    #[test]
    fn oklab_known_white() {
        let (l, a, b) = srgb_to_oklab(1.0, 1.0, 1.0);
        assert!((l - 1.0).abs() < 1e-3, "L={l}");
        assert!(a.abs() < 1e-3, "a={a}");
        assert!(b.abs() < 1e-3, "b={b}");
    }

    #[test]
    fn oklab_known_black() {
        let (l, a, b) = srgb_to_oklab(0.0, 0.0, 0.0);
        assert!(l.abs() < EPS, "L={l}");
        assert!(a.abs() < EPS, "a={a}");
        assert!(b.abs() < EPS, "b={b}");
    }

    #[test]
    fn oklab_l_in_range_for_srgb_gamut() {
        // Spot-check that L stays in [0, 1] for corners of the sRGB cube
        let corners = [
            (0.0_f32, 0.0, 0.0),
            (1.0, 0.0, 0.0),
            (0.0, 1.0, 0.0),
            (0.0, 0.0, 1.0),
            (1.0, 1.0, 0.0),
            (0.0, 1.0, 1.0),
            (1.0, 0.0, 1.0),
            (1.0, 1.0, 1.0),
        ];
        for (r, g, b) in corners {
            let (l, _, _) = srgb_to_oklab(r, g, b);
            assert!(
                (-EPS..=1.0 + EPS).contains(&l),
                "L out of range for ({r},{g},{b}): L={l}"
            );
        }
    }

    #[test]
    fn oklab_mix_at_zero_returns_first_color() {
        let (r, g, b) = oklab_mix(1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0);
        assert!(approx_eq(r, 1.0), "r={r}");
        assert!(approx_eq(g, 0.0), "g={g}");
        assert!(approx_eq(b, 0.0), "b={b}");
    }

    #[test]
    fn oklab_mix_at_one_returns_second_color() {
        let (r, g, b) = oklab_mix(1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0);
        assert!(approx_eq(r, 0.0), "r={r}");
        assert!(approx_eq(g, 0.0), "g={g}");
        assert!(approx_eq(b, 1.0), "b={b}");
    }

    #[test]
    fn oklab_mix_midpoint_is_in_gamut() {
        let (r, g, b) = oklab_mix(1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.5);
        assert!((0.0..=1.0).contains(&r), "r out of gamut: {r}");
        assert!((0.0..=1.0).contains(&g), "g out of gamut: {g}");
        assert!((0.0..=1.0).contains(&b), "b out of gamut: {b}");
    }

    #[test]
    fn oklab_mix_symmetric() {
        // mix(a, b, 0.5) should equal mix(b, a, 0.5)
        let m1 = oklab_mix(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.5);
        let m2 = oklab_mix(0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.5);
        assert!(tuple_approx_eq(m1, m2), "not symmetric: {m1:?} vs {m2:?}");
    }

    #[test]
    fn oklab_mix_black_white_midpoint() {
        // Midpoint between black and white in Oklab should be a medium gray
        let (r, g, b) = oklab_mix(0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.5);
        // All channels should be equal (achromatic)
        assert!(
            (r - g).abs() < EPS && (g - b).abs() < EPS,
            "not gray: {:?}",
            (r, g, b)
        );
        // Should be roughly mid-gray in sRGB (not necessarily 0.5 exactly due to Oklab L)
        assert!(r > 0.1 && r < 0.9, "gray value out of expected range: {r}");
    }

    #[test]
    fn srgb_to_oklab_over_range_is_finite() {
        // sRGB > 1.0 (HDR-style) — must not produce NaN.
        let (l, a, b) = srgb_to_oklab(1.5, 0.5, 0.5);
        assert!(
            l.is_finite() && a.is_finite() && b.is_finite(),
            "srgb_to_oklab(1.5,...) produced non-finite: {:?}",
            (l, a, b)
        );
    }

    #[test]
    fn oklab_to_srgb_out_of_gamut_is_finite() {
        // Push an extreme Oklab value — output may be out of [0,1] but must be finite.
        let (r, g, b) = oklab_to_srgb(1.0, 0.5, 0.5);
        assert!(
            r.is_finite() && g.is_finite() && b.is_finite(),
            "oklab_to_srgb with large a/b produced non-finite: {:?}",
            (r, g, b)
        );
    }
}
