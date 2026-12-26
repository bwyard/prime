//! How bright a color is, and how well two can be told apart.

use crate::srgb_to_linear;

/// Relative luminance (ITU-R BT.709). Input is linear RGB.
///
/// # Math
///   Y = 0.2126 * R + 0.7152 * G + 0.0722 * B
///
/// # Example
/// ```rust
/// let y = prime_color::luminance(1.0, 1.0, 1.0);
/// assert!((y - 1.0).abs() < 1e-4);
/// ```
#[must_use]
pub fn luminance(r: f32, g: f32, b: f32) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// WCAG contrast ratio between two sRGB colors. Returns value >= 1.
///
/// # Math
///   Converts both colors to linear RGB, computes relative luminance for each,
///   then: ratio = (L_lighter + 0.05) / (L_darker + 0.05)
///
/// # Example
/// ```rust
/// // White on black has maximum contrast (~21:1).
/// let ratio = prime_color::contrast_ratio(1.0, 1.0, 1.0, 0.0, 0.0, 0.0);
/// assert!(ratio >= 20.9);
/// ```
#[must_use]
pub fn contrast_ratio(r0: f32, g0: f32, b0: f32, r1: f32, g1: f32, b1: f32) -> f32 {
    let (lr0, lg0, lb0) = srgb_to_linear(r0, g0, b0);
    let (lr1, lg1, lb1) = srgb_to_linear(r1, g1, b1);
    let l0 = luminance(lr0, lg0, lb0);
    let l1 = luminance(lr1, lg1, lb1);
    let (lighter, darker) = if l0 > l1 { (l0, l1) } else { (l1, l0) };
    (lighter + 0.05) / (darker + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::approx_eq;

    #[test]
    fn luminance_white() {
        let y = luminance(1.0, 1.0, 1.0);
        assert!(approx_eq(y, 1.0), "luminance(white)={y}");
    }

    #[test]
    fn luminance_black() {
        let y = luminance(0.0, 0.0, 0.0);
        assert!(approx_eq(y, 0.0), "luminance(black)={y}");
    }

    #[test]
    fn luminance_green_dominates() {
        // Green has the largest coefficient (0.7152)
        let yr = luminance(1.0, 0.0, 0.0);
        let yg = luminance(0.0, 1.0, 0.0);
        let yb = luminance(0.0, 0.0, 1.0);
        assert!(
            yg > yr && yg > yb,
            "green should dominate: r={yr} g={yg} b={yb}"
        );
    }

    #[test]
    fn contrast_ratio_white_black() {
        let ratio = contrast_ratio(1.0, 1.0, 1.0, 0.0, 0.0, 0.0);
        assert!(ratio >= 21.0 - 0.1, "white/black contrast={ratio}");
    }

    #[test]
    fn contrast_ratio_same_color() {
        let ratio = contrast_ratio(0.5, 0.5, 0.5, 0.5, 0.5, 0.5);
        assert!(approx_eq(ratio, 1.0), "same color contrast={ratio}");
    }

    #[test]
    fn contrast_ratio_symmetric() {
        let r1 = contrast_ratio(1.0, 0.0, 0.0, 0.0, 0.0, 1.0);
        let r2 = contrast_ratio(0.0, 0.0, 1.0, 1.0, 0.0, 0.0);
        assert!(approx_eq(r1, r2), "not symmetric: {r1} vs {r2}");
    }
}
