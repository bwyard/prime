//! What the tests of several files share.

pub(crate) const EPS: f32 = 1e-4;

pub(crate) fn approx_eq(a: f32, b: f32) -> bool {
    (a - b).abs() < EPS
}

pub(crate) fn tuple_approx_eq(a: (f32, f32, f32), b: (f32, f32, f32)) -> bool {
    approx_eq(a.0, b.0) && approx_eq(a.1, b.1) && approx_eq(a.2, b.2)
}
