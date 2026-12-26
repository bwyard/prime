//! The little vector math that the rest needs.

/// Floating-point epsilon used in parallelism and near-zero tests.
pub(crate) const EPS: f32 = 1e-5;

#[inline]
pub(crate) fn dot3(a: (f32, f32, f32), b: (f32, f32, f32)) -> f32 {
    a.0 * b.0 + a.1 * b.1 + a.2 * b.2
}

#[inline]
pub(crate) fn sub3(a: (f32, f32, f32), b: (f32, f32, f32)) -> (f32, f32, f32) {
    (a.0 - b.0, a.1 - b.1, a.2 - b.2)
}

/// Clamp a scalar to [lo, hi].
#[inline]
pub(crate) fn clamp(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi)
}
