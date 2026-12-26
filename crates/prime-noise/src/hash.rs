//! A number for each corner of the grid, and the way between them.

/// Mulberry32-variant hash: maps a `u32` to a pseudo-random `u32`.
///
/// Used internally to construct lattice hashes without external RNG crates.
#[inline]
fn hash_u32(x: u32) -> u32 {
    let x = x.wrapping_add(0x6D2B_79F5);
    let x = (x ^ (x >> 15)).wrapping_mul(x | 1);
    let x = x ^ x.wrapping_add((x ^ (x >> 7)).wrapping_mul(x | 0x3D));
    x ^ (x >> 14)
}

/// The lattice cell a coordinate falls in.
#[expect(
    clippy::cast_possible_truncation,
    reason = "cells are whole numbers, and all coordinates beyond `i32` share the last one"
)]
#[inline]
pub(crate) fn cell(x: f32) -> i32 {
    x.floor() as i32
}

/// Which of `count` gradients belongs to a hash in [0, 1].
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a hash is never negative, and only its whole part counts"
)]
#[inline]
pub(crate) fn pick(h: f32, count: usize) -> usize {
    (h * count as f32) as usize % count
}

/// Hash a 2-D integer lattice coordinate to a `f32` in [0, 1].
#[inline]
pub(crate) fn hash_2d(xi: i32, yi: i32) -> f32 {
    let h = hash_u32(hash_u32(xi.cast_unsigned()).wrapping_add(yi.cast_unsigned()));
    (h as f32) / (u32::MAX as f32)
}

/// Hash a 2-D integer lattice coordinate with an additional seed word.
///
/// Used by `worley_2d` so that different seeds yield independent feature-point fields.
#[inline]
pub(crate) fn hash_2d_seeded(xi: i32, yi: i32, seed: u32) -> f32 {
    let h = hash_u32(
        hash_u32(xi.cast_unsigned())
            .wrapping_add(yi.cast_unsigned())
            .wrapping_add(seed),
    );
    (h as f32) / (u32::MAX as f32)
}

/// Smoothstep fade curve: `t*t*(3 - 2*t)`.
///
/// Maps `t` in [0, 1] to [0, 1] with zero derivative at both endpoints.
#[inline]
pub(crate) fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Linear interpolation: `a + t * (b - a)`.
#[inline]
pub(crate) fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + t * (b - a)
}

/// Hash a 3-D integer lattice coordinate to a `f32` in [0, 1].
#[inline]
pub(crate) fn hash_3d(xi: i32, yi: i32, zi: i32) -> f32 {
    let h = hash_u32(
        hash_u32(hash_u32(xi.cast_unsigned()).wrapping_add(yi.cast_unsigned()))
            .wrapping_add(zi.cast_unsigned()),
    );
    (h as f32) / (u32::MAX as f32)
}

#[cfg(test)]
mod tests {
    use crate::worley_2d;

    #[test]
    fn worley_center_cell_plausible() {
        // At the centre of a cell the nearest feature is somewhere in the
        // surrounding 3x3 block — distance must be > 0.
        let d = worley_2d(0.5, 0.5, 7);
        assert!(d > 0.0, "distance at cell centre should be positive");
    }
}
