//! Hue, saturation and lightness.

/// Converts an sRGB color to HSL.
///
/// # Math
///   max = max(r, g, b), min = min(r, g, b), delta = max - min
///
///   L = (max + min) / 2
///
///   S = 0                         if delta == 0
///       delta / (1 - |2L - 1|)    otherwise
///
///   H = 60 * ((g - b) / delta mod 6)   if max == r
///       60 * ((b - r) / delta + 2)     if max == g
///       60 * ((r - g) / delta + 4)     if max == b
///       0                              if delta == 0
///
/// # Arguments
/// * `r` - red in sRGB, `[0, 1]`
/// * `g` - green in sRGB, `[0, 1]`
/// * `b` - blue in sRGB, `[0, 1]`
///
/// # Returns
/// `(h, s, l)` where:
/// * `h` ∈ `[0, 360)` — hue in degrees
/// * `s` ∈ `[0, 1]` — saturation
/// * `l` ∈ `[0, 1]` — lightness
///
/// # Edge cases
/// * Achromatic colors (r == g == b) → `h = 0`, `s = 0`
/// * Pure white `(1, 1, 1)` → `(0, 0, 1)`
/// * Pure black `(0, 0, 0)` → `(0, 0, 0)`
///
/// # Example
/// ```rust
/// let (h, s, l) = prime_color::srgb_to_hsl(1.0, 0.0, 0.0);
/// assert!((h - 0.0).abs() < 1e-4);
/// assert!((s - 1.0).abs() < 1e-4);
/// assert!((l - 0.5).abs() < 1e-4);
/// ```
#[expect(clippy::float_cmp, reason = "`max` is one of the three")]
#[must_use]
pub fn srgb_to_hsl(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let l = (max + min) * 0.5;

    let s = if delta < f32::EPSILON {
        0.0
    } else {
        delta / (1.0 - (2.0 * l - 1.0).abs())
    };

    let h = if delta < f32::EPSILON {
        0.0
    } else if max == r {
        let raw = (g - b) / delta;
        // fmod into [0, 6) then scale
        let sector = raw - 6.0 * (raw / 6.0).floor();
        60.0 * sector
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };

    (h, s, l)
}

/// Helper used by `hsl_to_srgb`.
///
/// # Math
///   Standard HSL-to-RGB sector function.
///   p, q computed from l and s; k selects the hue sector.
#[inline]
fn hsl_component(p: f32, q: f32, t: f32) -> f32 {
    let t = if t < 0.0 {
        t + 1.0
    } else if t > 1.0 {
        t - 1.0
    } else {
        t
    };
    if t < 1.0 / 6.0 {
        p + (q - p) * 6.0 * t
    } else if t < 1.0 / 2.0 {
        q
    } else if t < 2.0 / 3.0 {
        p + (q - p) * (2.0 / 3.0 - t) * 6.0
    } else {
        p
    }
}

/// Converts an HSL color to sRGB.
///
/// # Math
///   if s == 0: r = g = b = l  (achromatic)
///   else:
///     q = l + s - l*s          if l < 0.5
///         l*(1+s)               otherwise
///     p = 2*l - q
///     r = hsl_component(p, q, h/360 + 1/3)
///     g = hsl_component(p, q, h/360)
///     b = hsl_component(p, q, h/360 - 1/3)
///
/// # Arguments
/// * `h` - hue in degrees, `[0, 360)` (values outside are wrapped)
/// * `s` - saturation, `[0, 1]`
/// * `l` - lightness, `[0, 1]`
///
/// # Returns
/// sRGB tuple `(r, g, b)`, each in `[0, 1]`.
///
/// # Edge cases
/// * `s == 0` → achromatic gray at lightness `l`
/// * `l == 0` → `(0, 0, 0)` regardless of hue or saturation
/// * `l == 1` → `(1, 1, 1)` regardless of hue or saturation
/// * Hue wraps naturally via the modular arithmetic in `hsl_component`.
///
/// # Example
/// ```rust
/// let (r, g, b) = prime_color::hsl_to_srgb(120.0, 1.0, 0.5);
/// // Pure green
/// assert!(r < 1e-4);
/// assert!((g - 1.0).abs() < 1e-4);
/// assert!(b < 1e-4);
/// ```
#[must_use]
pub fn hsl_to_srgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    if s < f32::EPSILON {
        return (l, l, l);
    }

    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hk = h / 360.0;

    let r = hsl_component(p, q, hk + 1.0 / 3.0);
    let g = hsl_component(p, q, hk);
    let b = hsl_component(p, q, hk - 1.0 / 3.0);

    (r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{EPS, approx_eq, tuple_approx_eq};

    #[test]
    fn hsl_roundtrip_red() {
        let original = (1.0_f32, 0.0_f32, 0.0_f32);
        let (h, s, l) = srgb_to_hsl(original.0, original.1, original.2);
        let back = hsl_to_srgb(h, s, l);
        assert!(tuple_approx_eq(back, original), "round-trip red: {back:?}");
    }

    #[test]
    fn hsl_roundtrip_green() {
        let original = (0.0_f32, 1.0_f32, 0.0_f32);
        let (h, s, l) = srgb_to_hsl(original.0, original.1, original.2);
        let back = hsl_to_srgb(h, s, l);
        assert!(
            tuple_approx_eq(back, original),
            "round-trip green: {back:?}"
        );
    }

    #[test]
    fn hsl_roundtrip_blue() {
        let original = (0.0_f32, 0.0_f32, 1.0_f32);
        let (h, s, l) = srgb_to_hsl(original.0, original.1, original.2);
        let back = hsl_to_srgb(h, s, l);
        assert!(tuple_approx_eq(back, original), "round-trip blue: {back:?}");
    }

    #[test]
    fn hsl_roundtrip_arbitrary() {
        let original = (0.2_f32, 0.7_f32, 0.4_f32);
        let (h, s, l) = srgb_to_hsl(original.0, original.1, original.2);
        let back = hsl_to_srgb(h, s, l);
        assert!(
            tuple_approx_eq(back, original),
            "round-trip arbitrary: {back:?}"
        );
    }

    #[test]
    fn hsl_roundtrip_black() {
        let (h, s, l) = srgb_to_hsl(0.0, 0.0, 0.0);
        let back = hsl_to_srgb(h, s, l);
        assert!(tuple_approx_eq(back, (0.0, 0.0, 0.0)));
    }

    #[test]
    fn hsl_roundtrip_white() {
        let (h, s, l) = srgb_to_hsl(1.0, 1.0, 1.0);
        let back = hsl_to_srgb(h, s, l);
        assert!(tuple_approx_eq(back, (1.0, 1.0, 1.0)));
    }

    #[test]
    fn hsl_known_red() {
        let (h, s, l) = srgb_to_hsl(1.0, 0.0, 0.0);
        assert!(approx_eq(h, 0.0) || approx_eq(h, 360.0), "h={h}");
        assert!(approx_eq(s, 1.0), "s={s}");
        assert!(approx_eq(l, 0.5), "l={l}");
    }

    #[test]
    fn hsl_known_green() {
        let (h, s, l) = srgb_to_hsl(0.0, 1.0, 0.0);
        assert!(approx_eq(h, 120.0), "h={h}");
        assert!(approx_eq(s, 1.0), "s={s}");
        assert!(approx_eq(l, 0.5), "l={l}");
    }

    #[test]
    fn hsl_known_blue() {
        let (h, s, l) = srgb_to_hsl(0.0, 0.0, 1.0);
        assert!(approx_eq(h, 240.0), "h={h}");
        assert!(approx_eq(s, 1.0), "s={s}");
        assert!(approx_eq(l, 0.5), "l={l}");
    }

    #[test]
    fn hsl_known_cyan() {
        let (h, s, l) = srgb_to_hsl(0.0, 1.0, 1.0);
        assert!(approx_eq(h, 180.0), "h={h}");
        assert!(approx_eq(s, 1.0), "s={s}");
        assert!(approx_eq(l, 0.5), "l={l}");
    }

    #[test]
    fn hsl_known_mid_gray() {
        let (_, s, l) = srgb_to_hsl(0.5, 0.5, 0.5);
        assert!(approx_eq(s, 0.0), "s={s}");
        assert!(approx_eq(l, 0.5), "l={l}");
    }

    #[test]
    fn hsl_hue_in_range() {
        let samples = [
            (1.0_f32, 0.0, 0.0),
            (0.0, 1.0, 0.0),
            (0.0, 0.0, 1.0),
            (1.0, 1.0, 0.0),
            (0.0, 1.0, 1.0),
            (1.0, 0.0, 1.0),
            (0.3, 0.6, 0.9),
            (0.9, 0.1, 0.4),
        ];
        for (r, g, b) in samples {
            let (h, _, _) = srgb_to_hsl(r, g, b);
            assert!(
                (0.0..360.0 + EPS).contains(&h),
                "hue out of range for ({r},{g},{b}): h={h}"
            );
        }
    }

    #[test]
    fn hsl_to_srgb_hue_boundary_is_finite() {
        // h=0.0 and h=1.0 are both valid boundary values — must be finite.
        let at_0 = hsl_to_srgb(0.0, 1.0, 0.5);
        let at_1 = hsl_to_srgb(1.0, 1.0, 0.5);
        assert!(at_0.0.is_finite() && at_0.1.is_finite() && at_0.2.is_finite());
        assert!(at_1.0.is_finite() && at_1.1.is_finite() && at_1.2.is_finite());
        // Both endpoints should be red-family (high red channel)
        assert!(
            at_0.0 > 0.9 && at_1.0 > 0.9,
            "h=0 and h=1 should both be red-family; got {at_0:?} and {at_1:?}"
        );
    }
}
