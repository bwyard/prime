//! The slopes that Perlin and simplex noise have at each corner.

use crate::hash::pick;

/// Eight unit gradient vectors evenly spaced around the circle.
///
/// Index is derived from a lattice hash, giving eight possible dot-product orientations.
const FRAC_1_SQRT_2: f32 = std::f32::consts::FRAC_1_SQRT_2;

const GRADIENTS: [(f32, f32); 8] = [
    (1.0, 0.0),
    (FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    (0.0, 1.0),
    (-FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    (-1.0, 0.0),
    (-FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
    (0.0, -1.0),
    (FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
];

/// Map a lattice hash value in [0, 1] to one of the eight gradient vectors.
#[expect(clippy::indexing_slicing, reason = "`pick` stays below the length")]
#[inline]
pub(crate) fn gradient(h: f32) -> (f32, f32) {
    GRADIENTS[pick(h, GRADIENTS.len())]
}

/// Dot product of gradient `g` with offset `(dx, dy)`.
#[inline]
pub(crate) fn grad_dot(g: (f32, f32), dx: f32, dy: f32) -> f32 {
    g.0 * dx + g.1 * dy
}

/// Twelve gradient vectors: midpoints of the edges of a unit cube.
///
/// Used by `perlin_3d` and `simplex_3d`.
const GRADIENTS_3D: [(f32, f32, f32); 12] = [
    (1.0, 1.0, 0.0),
    (-1.0, 1.0, 0.0),
    (1.0, -1.0, 0.0),
    (-1.0, -1.0, 0.0),
    (1.0, 0.0, 1.0),
    (-1.0, 0.0, 1.0),
    (1.0, 0.0, -1.0),
    (-1.0, 0.0, -1.0),
    (0.0, 1.0, 1.0),
    (0.0, -1.0, 1.0),
    (0.0, 1.0, -1.0),
    (0.0, -1.0, -1.0),
];

/// Map a lattice hash in [0, 1] to one of the twelve 3-D gradient vectors.
#[expect(clippy::indexing_slicing, reason = "`pick` stays below the length")]
#[inline]
pub(crate) fn gradient_3d(h: f32) -> (f32, f32, f32) {
    GRADIENTS_3D[pick(h, GRADIENTS_3D.len())]
}

/// Dot product of a 3-D gradient with offset `(dx, dy, dz)`.
#[inline]
pub(crate) fn grad_dot_3d(g: (f32, f32, f32), dx: f32, dy: f32, dz: f32) -> f32 {
    g.0 * dx + g.1 * dy + g.2 * dz
}
