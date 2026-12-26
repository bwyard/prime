//! Colors that go with another one.

use crate::{hsl_to_srgb, srgb_to_hsl};

/// Complementary color — rotate hue by 180 degrees in HSL.
///
/// # Example
/// ```rust
/// let (r, g, b) = prime_color::palette_complementary(1.0, 0.0, 0.0);
/// // Red's complement is cyan
/// assert!(r < 0.1);
/// assert!((g - 1.0).abs() < 1e-3);
/// assert!((b - 1.0).abs() < 1e-3);
/// ```
#[must_use]
pub fn palette_complementary(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let (h, s, l) = srgb_to_hsl(r, g, b);
    hsl_to_srgb((h + 180.0) % 360.0, s, l)
}

/// Triadic palette — two colors at +120 and +240 degrees in HSL.
///
/// # Example
/// ```rust
/// let ((r1, g1, b1), (r2, g2, b2)) = prime_color::palette_triadic(1.0, 0.0, 0.0);
/// // Red → green-ish, blue-ish
/// assert!(g1 > 0.9);
/// assert!(b2 > 0.9);
/// ```
#[must_use]
pub fn palette_triadic(r: f32, g: f32, b: f32) -> ((f32, f32, f32), (f32, f32, f32)) {
    let (h, s, l) = srgb_to_hsl(r, g, b);
    (
        hsl_to_srgb((h + 120.0) % 360.0, s, l),
        hsl_to_srgb((h + 240.0) % 360.0, s, l),
    )
}

/// Analogous palette — two colors at +30 and -30 degrees in HSL.
///
/// # Example
/// ```rust
/// let ((r1, g1, _b1), (r2, _g2, b2)) = prime_color::palette_analogous(1.0, 0.0, 0.0);
/// // Red ±30° → orange-ish and magenta-ish
/// assert!(r1 > 0.5);
/// assert!(r2 > 0.5);
/// ```
#[must_use]
pub fn palette_analogous(r: f32, g: f32, b: f32) -> ((f32, f32, f32), (f32, f32, f32)) {
    let (h, s, l) = srgb_to_hsl(r, g, b);
    (
        hsl_to_srgb((h + 30.0) % 360.0, s, l),
        hsl_to_srgb((h + 330.0) % 360.0, s, l),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::tuple_approx_eq;

    #[test]
    fn palette_complementary_red_to_cyan() {
        let (r, g, b) = palette_complementary(1.0, 0.0, 0.0);
        // Red's complement in HSL is cyan (0, 1, 1)
        assert!(r < 0.1, "r={r}");
        assert!((g - 1.0).abs() < 1e-3, "g={g}");
        assert!((b - 1.0).abs() < 1e-3, "b={b}");
    }

    #[test]
    fn palette_complementary_roundtrip() {
        // Complement of complement should return original
        let original = (0.8_f32, 0.2_f32, 0.4_f32);
        let comp = palette_complementary(original.0, original.1, original.2);
        let back = palette_complementary(comp.0, comp.1, comp.2);
        assert!(
            tuple_approx_eq(back, original),
            "double complement failed: {back:?} vs {original:?}"
        );
    }

    #[test]
    fn palette_triadic_red() {
        let ((r1, g1, b1), (r2, g2, b2)) = palette_triadic(1.0, 0.0, 0.0);
        // Red + 120° = green, Red + 240° = blue
        assert!(
            g1 > 0.9,
            "first triadic should be green-ish: ({r1},{g1},{b1})"
        );
        assert!(
            b2 > 0.9,
            "second triadic should be blue-ish: ({r2},{g2},{b2})"
        );
    }

    #[test]
    fn palette_analogous_red() {
        let ((r1, _g1, _b1), (r2, _g2, _b2)) = palette_analogous(1.0, 0.0, 0.0);
        // Both analogous colors of red should still have significant red
        assert!(r1 > 0.5, "first analogous should be reddish: r={r1}");
        assert!(r2 > 0.5, "second analogous should be reddish: r={r2}");
    }
}
