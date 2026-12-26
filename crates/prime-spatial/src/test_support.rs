//! What the tests of several files share.

pub(crate) const EPSILON: f32 = 1e-5;

pub(crate) fn approx_eq(a: f32, b: f32) -> bool {
    (a - b).abs() < EPSILON
}
