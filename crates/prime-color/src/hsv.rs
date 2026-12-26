//! Hue, saturation and value.

/// Convert sRGB to HSV. Returns `(h, s, v)` where `h` in `[0, 360)`, `s` and `v` in `[0, 1]`.
///
/// # Math
///   max = max(r, g, b), min = min(r, g, b), delta = max - min
///
///   V = max
///   S = 0              if max == 0
///       delta / max    otherwise
///   H = (same sector logic as HSL)
///
/// # Edge cases
/// * Achromatic inputs → `h = 0`, `s = 0`
/// * Pure black → `(0, 0, 0)`
/// * Pure white → `(0, 0, 1)`
///
/// # Example
/// ```rust
/// let (h, s, v) = prime_color::srgb_to_hsv(1.0, 0.0, 0.0);
/// assert!((h - 0.0).abs() < 1e-4);
/// assert!((s - 1.0).abs() < 1e-4);
/// assert!((v - 1.0).abs() < 1e-4);
/// ```
#[expect(clippy::float_cmp, reason = "`max` is one of the three")]
#[must_use]
pub fn srgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let v = max;
    let s = if max == 0.0 { 0.0 } else { delta / max };
    let h = if delta == 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / delta) % 6.0)
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    let h = if h < 0.0 { h + 360.0 } else { h };
    (h, s, v)
}

/// Convert HSV to sRGB. `h` in `[0, 360)`, `s` and `v` in `[0, 1]`.
///
/// # Math
///   C = V * S
///   H' = H / 60
///   X = C * (1 - |H' mod 2 - 1|)
///   m = V - C
///   Select (R1, G1, B1) by sector, then add m.
///
/// # Edge cases
/// * `s == 0` → achromatic gray at value `v`
/// * `v == 0` → black regardless of h or s
///
/// # Example
/// ```rust
/// let (r, g, b) = prime_color::hsv_to_srgb(120.0, 1.0, 1.0);
/// assert!(r < 1e-4);
/// assert!((g - 1.0).abs() < 1e-4);
/// assert!(b < 1e-4);
/// ```
#[must_use]
pub fn hsv_to_srgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let c = v * s;
    let h2 = h / 60.0;
    let x = c * (1.0 - ((h2 % 2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h2 < 1.0 {
        (c, x, 0.0)
    } else if h2 < 2.0 {
        (x, c, 0.0)
    } else if h2 < 3.0 {
        (0.0, c, x)
    } else if h2 < 4.0 {
        (0.0, x, c)
    } else if h2 < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    (r + m, g + m, b + m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{approx_eq, tuple_approx_eq};

    #[test]
    fn hsv_roundtrip_red() {
        let original = (1.0_f32, 0.0_f32, 0.0_f32);
        let (h, s, v) = srgb_to_hsv(original.0, original.1, original.2);
        let back = hsv_to_srgb(h, s, v);
        assert!(tuple_approx_eq(back, original), "round-trip red: {back:?}");
    }

    #[test]
    fn hsv_roundtrip_green() {
        let original = (0.0_f32, 1.0_f32, 0.0_f32);
        let (h, s, v) = srgb_to_hsv(original.0, original.1, original.2);
        let back = hsv_to_srgb(h, s, v);
        assert!(
            tuple_approx_eq(back, original),
            "round-trip green: {back:?}"
        );
    }

    #[test]
    fn hsv_roundtrip_blue() {
        let original = (0.0_f32, 0.0_f32, 1.0_f32);
        let (h, s, v) = srgb_to_hsv(original.0, original.1, original.2);
        let back = hsv_to_srgb(h, s, v);
        assert!(tuple_approx_eq(back, original), "round-trip blue: {back:?}");
    }

    #[test]
    fn hsv_roundtrip_arbitrary() {
        let original = (0.3_f32, 0.6_f32, 0.9_f32);
        let (h, s, v) = srgb_to_hsv(original.0, original.1, original.2);
        let back = hsv_to_srgb(h, s, v);
        assert!(
            tuple_approx_eq(back, original),
            "round-trip arbitrary: {back:?}"
        );
    }

    #[test]
    fn hsv_roundtrip_black() {
        let (h, s, v) = srgb_to_hsv(0.0, 0.0, 0.0);
        let back = hsv_to_srgb(h, s, v);
        assert!(tuple_approx_eq(back, (0.0, 0.0, 0.0)));
    }

    #[test]
    fn hsv_roundtrip_white() {
        let (h, s, v) = srgb_to_hsv(1.0, 1.0, 1.0);
        let back = hsv_to_srgb(h, s, v);
        assert!(tuple_approx_eq(back, (1.0, 1.0, 1.0)));
    }

    #[test]
    fn hsv_known_red() {
        let (h, s, v) = srgb_to_hsv(1.0, 0.0, 0.0);
        assert!(approx_eq(h, 0.0), "h={h}");
        assert!(approx_eq(s, 1.0), "s={s}");
        assert!(approx_eq(v, 1.0), "v={v}");
    }

    #[test]
    fn hsv_known_green() {
        let (h, s, v) = srgb_to_hsv(0.0, 1.0, 0.0);
        assert!(approx_eq(h, 120.0), "h={h}");
        assert!(approx_eq(s, 1.0), "s={s}");
        assert!(approx_eq(v, 1.0), "v={v}");
    }
}
