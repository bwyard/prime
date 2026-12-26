//! What `prime-spatial` has, for JavaScript.

use wasm_bindgen::prelude::*;

/// Frustum cull an AABB against 6 planes. Each plane is `[nx, ny, nz, d]`.
/// `planes_flat` is `[nx0, ny0, nz0, d0, nx1, ny1, nz1, d1, ..., nx5, ny5, nz5, d5]` (24 floats).
/// Returns `1.0` if visible, `0.0` if culled.
#[expect(clippy::indexing_slicing, reason = "the caller passes 24 numbers")]
#[wasm_bindgen]
#[must_use]
pub fn frustum_cull_aabb(
    min_x: f32,
    min_y: f32,
    min_z: f32,
    max_x: f32,
    max_y: f32,
    max_z: f32,
    planes_flat: &[f32],
) -> f32 {
    let planes: [(f32, f32, f32, f32); 6] = [
        (
            planes_flat[0],
            planes_flat[1],
            planes_flat[2],
            planes_flat[3],
        ),
        (
            planes_flat[4],
            planes_flat[5],
            planes_flat[6],
            planes_flat[7],
        ),
        (
            planes_flat[8],
            planes_flat[9],
            planes_flat[10],
            planes_flat[11],
        ),
        (
            planes_flat[12],
            planes_flat[13],
            planes_flat[14],
            planes_flat[15],
        ),
        (
            planes_flat[16],
            planes_flat[17],
            planes_flat[18],
            planes_flat[19],
        ),
        (
            planes_flat[20],
            planes_flat[21],
            planes_flat[22],
            planes_flat[23],
        ),
    ];
    if prime_spatial::frustum_cull_aabb((min_x, min_y, min_z), (max_x, max_y, max_z), &planes) {
        1.0
    } else {
        0.0
    }
}
