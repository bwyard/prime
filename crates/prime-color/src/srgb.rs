//! Between sRGB and linear light.

/// Converts a single sRGB component to linear light (gamma decode).
///
/// # Math
///   if c <= 0.04045: c / 12.92
///   else:            ((c + 0.055) / 1.055) ^ 2.4
#[inline]
fn srgb_channel_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Converts a single linear light component to sRGB (gamma encode).
///
/// # Math
///   if c <= 0.0031308: 12.92 * c
///   else:              1.055 * c^(1/2.4) - 0.055
#[inline]
fn linear_channel_to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// Converts an sRGB color (gamma-encoded) to linear RGB.
///
/// # Math
///   Per-channel:
///   if c <= 0.04045: c / 12.92
///   else:            ((c + 0.055) / 1.055) ^ 2.4
///
/// # Arguments
/// * `r` - red component in sRGB, typically `[0, 1]`
/// * `g` - green component in sRGB, typically `[0, 1]`
/// * `b` - blue component in sRGB, typically `[0, 1]`
///
/// # Returns
/// Linear RGB tuple `(r, g, b)`. Values outside `[0, 1]` are preserved (not clamped).
///
/// # Edge cases
/// * `0.0` → `0.0` (black stays black)
/// * `1.0` → `1.0` (white stays white)
/// * Values slightly above `0.04045` use the power branch; continuity is maintained by the IEC standard.
///
/// # Example
/// ```rust
/// let (r, g, b) = prime_color::srgb_to_linear(0.5, 0.5, 0.5);
/// // approximately (0.2140, 0.2140, 0.2140)
/// assert!((r - 0.2140).abs() < 1e-3);
/// ```
#[must_use]
pub fn srgb_to_linear(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    (
        srgb_channel_to_linear(r),
        srgb_channel_to_linear(g),
        srgb_channel_to_linear(b),
    )
}

/// Converts a linear RGB color to sRGB (gamma-encoded).
///
/// # Math
///   Per-channel:
///   if c <= 0.0031308: 12.92 * c
///   else:              1.055 * c^(1/2.4) - 0.055
///
/// # Arguments
/// * `r` - red component in linear RGB, typically `[0, 1]`
/// * `g` - green component in linear RGB, typically `[0, 1]`
/// * `b` - blue component in linear RGB, typically `[0, 1]`
///
/// # Returns
/// sRGB tuple `(r, g, b)`. Values outside `[0, 1]` are preserved (not clamped).
///
/// # Edge cases
/// * `0.0` → `0.0`
/// * `1.0` → `1.0`
/// * Negative linear values produce negative sRGB (caller must clamp if needed).
///
/// # Example
/// ```rust
/// let (r, g, b) = prime_color::linear_to_srgb(0.2140, 0.2140, 0.2140);
/// assert!((r - 0.5).abs() < 1e-3);
/// ```
#[must_use]
pub fn linear_to_srgb(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    (
        linear_channel_to_srgb(r),
        linear_channel_to_srgb(g),
        linear_channel_to_srgb(b),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::tuple_approx_eq;

    #[test]
    fn srgb_linear_roundtrip_mid_gray() {
        let original = (0.5_f32, 0.5_f32, 0.5_f32);
        let linear = srgb_to_linear(original.0, original.1, original.2);
        let back = linear_to_srgb(linear.0, linear.1, linear.2);
        assert!(
            tuple_approx_eq(back, original),
            "round-trip mid-gray failed: {back:?}"
        );
    }

    #[test]
    fn srgb_linear_roundtrip_black() {
        let linear = srgb_to_linear(0.0, 0.0, 0.0);
        let back = linear_to_srgb(linear.0, linear.1, linear.2);
        assert!(tuple_approx_eq(back, (0.0, 0.0, 0.0)));
    }

    #[test]
    fn srgb_linear_roundtrip_white() {
        let linear = srgb_to_linear(1.0, 1.0, 1.0);
        let back = linear_to_srgb(linear.0, linear.1, linear.2);
        assert!(tuple_approx_eq(back, (1.0, 1.0, 1.0)));
    }

    #[test]
    fn srgb_to_linear_known_value() {
        // 0.5 sRGB → ~0.2140 linear (standard reference)
        let (r, _, _) = srgb_to_linear(0.5, 0.5, 0.5);
        assert!((r - 0.2140).abs() < 1e-3, "expected ~0.2140, got {r}");
    }

    #[test]
    fn linear_to_srgb_known_value() {
        let (r, _, _) = linear_to_srgb(0.2140, 0.2140, 0.2140);
        assert!((r - 0.5).abs() < 1e-3, "expected ~0.5, got {r}");
    }

    #[test]
    fn srgb_to_linear_over_range_is_finite() {
        let (lr, lg, lb) = srgb_to_linear(2.0, 0.0, 0.0);
        assert!(lr.is_finite() && lg.is_finite() && lb.is_finite());
    }
}
