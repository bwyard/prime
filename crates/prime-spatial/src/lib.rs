//! `prime-spatial` — Spatial queries: ray tests, AABB operations, frustum culling.
//!
//! All public functions are **pure** (LOAD + COMPUTE only). No `&mut`. No hidden state.
//! Same inputs always produce the same output.
//!
//! All 3-D points and vectors are plain `(f32, f32, f32)` tuples for zero-cost interop.
//!
//! # Modules
//! - Ray intersection — AABB, sphere, plane
//! - AABB — overlap, containment, union, closest point
//! - Frustum — sphere and AABB culling against six half-spaces

#![forbid(unsafe_code)]

mod aabb;
mod frustum;
mod ray;
#[cfg(test)]
mod test_support;
mod vector;

pub use aabb::{aabb_closest_point, aabb_contains, aabb_overlaps, aabb_union};
pub use frustum::{frustum_cull_aabb, frustum_cull_sphere};
pub use ray::{ray_aabb, ray_plane, ray_sphere};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
