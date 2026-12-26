//! What `prime-sdf` has, for JavaScript.

use wasm_bindgen::prelude::*;

/// Sphere SDF. `p` and `center` are world-space coords.
#[wasm_bindgen]
#[must_use]
pub fn sdf_sphere(px: f32, py: f32, pz: f32, cx: f32, cy: f32, cz: f32, radius: f32) -> f32 {
    prime_sdf::sphere(
        glam::Vec3::new(px, py, pz),
        glam::Vec3::new(cx, cy, cz),
        radius,
    )
}

/// Axis-aligned box SDF. `half_extents` is half-size on each axis.
#[wasm_bindgen]
#[must_use]
pub fn sdf_box(
    px: f32,
    py: f32,
    pz: f32,
    cx: f32,
    cy: f32,
    cz: f32,
    hx: f32,
    hy: f32,
    hz: f32,
) -> f32 {
    prime_sdf::box_3d(
        glam::Vec3::new(px, py, pz),
        glam::Vec3::new(cx, cy, cz),
        glam::Vec3::new(hx, hy, hz),
    )
}

/// Torus SDF. `major` = ring radius, `minor` = tube radius.
#[wasm_bindgen]
#[must_use]
pub fn sdf_torus(
    px: f32,
    py: f32,
    pz: f32,
    cx: f32,
    cy: f32,
    cz: f32,
    major: f32,
    minor: f32,
) -> f32 {
    prime_sdf::torus(
        glam::Vec3::new(px, py, pz),
        glam::Vec3::new(cx, cy, cz),
        major,
        minor,
    )
}

/// Capsule SDF. `a` and `b` are endpoint centers.
#[wasm_bindgen]
#[must_use]
pub fn sdf_capsule(
    px: f32,
    py: f32,
    pz: f32,
    ax: f32,
    ay: f32,
    az: f32,
    bx: f32,
    by: f32,
    bz: f32,
    r: f32,
) -> f32 {
    prime_sdf::capsule_3d(
        glam::Vec3::new(px, py, pz),
        glam::Vec3::new(ax, ay, az),
        glam::Vec3::new(bx, by, bz),
        r,
    )
}

/// Plane SDF. `normal` must be unit length.
#[wasm_bindgen]
#[must_use]
pub fn sdf_plane(px: f32, py: f32, pz: f32, nx: f32, ny: f32, nz: f32, offset: f32) -> f32 {
    prime_sdf::plane(
        glam::Vec3::new(px, py, pz),
        glam::Vec3::new(nx, ny, nz),
        offset,
    )
}

/// Boolean union of two SDF values.
#[wasm_bindgen]
#[must_use]
pub fn sdf_union(a: f32, b: f32) -> f32 {
    prime_sdf::union(a, b)
}

/// Subtract shape 2 from shape 1.
#[wasm_bindgen]
#[must_use]
pub fn sdf_subtract(a: f32, b: f32) -> f32 {
    prime_sdf::subtract(a, b)
}

/// Boolean intersection of two SDF values.
#[wasm_bindgen]
#[must_use]
pub fn sdf_intersection(a: f32, b: f32) -> f32 {
    prime_sdf::intersection(a, b)
}

/// Smooth union of two SDF values (polynomial smooth min).
#[wasm_bindgen]
#[must_use]
pub fn sdf_smooth_union(a: f32, b: f32, k: f32) -> f32 {
    prime_sdf::smooth_union(a, b, k)
}

/// Smooth subtraction of d2 from d1.
#[wasm_bindgen]
#[must_use]
pub fn sdf_smooth_subtract(a: f32, b: f32, k: f32) -> f32 {
    prime_sdf::smooth_subtract(a, b, k)
}

/// Smooth intersection of two SDF values.
#[wasm_bindgen]
#[must_use]
pub fn sdf_smooth_intersection(a: f32, b: f32, k: f32) -> f32 {
    prime_sdf::smooth_intersection(a, b, k)
}
