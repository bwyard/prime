//! `prime-voronoi` — Voronoi diagrams and Lloyd relaxation.
//!
//! All public functions are pure (LOAD + COMPUTE only). No `&mut`, no side effects,
//! no hidden state.
//!
//! # Temporal Assembly Model
//! - **LOAD** — read parameters (query point, seed points, sample points)
//! - **COMPUTE** — pure geometry (distance comparisons, centroid sums)
//! - **APPEND** — return new state as owned value
//!
//! STORE and JUMP do not exist here.
//!
//! # Included
//! - `voronoi_nearest_2d` — find nearest seed index and F1 distance
//! - `voronoi_f1_f2_2d` — F1 (nearest) and F2 (second-nearest) distances
//! - `lloyd_relax_step_2d` — one Lloyd relaxation step (sample-based)
//!
//! - `delaunay_2d` — Delaunay triangulation via Bowyer-Watson

#![forbid(unsafe_code)]

mod delaunay;
mod lloyd;
mod nearest;

pub use delaunay::delaunay_2d;
pub use lloyd::lloyd_relax_step_2d;
pub use nearest::{voronoi_f1_f2_2d, voronoi_nearest_2d};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
