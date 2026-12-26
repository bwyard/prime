//! prime-sdf — Signed distance functions: the distance from a point to a shape, negative inside it.
//!
//! All public functions are pure. Everything is also exported from the root.

#![forbid(unsafe_code)]

/// Moving, turning and repeating the space a shape is in.
pub mod domain;
/// Joining shapes and cutting them out of each other.
pub mod ops;
/// The shapes themselves.
pub mod primitives;

// Flat re-exports for ergonomics
pub use domain::transforms::*;
pub use ops::boolean::*;
pub use ops::smooth::*;
pub use primitives::d2::*;
pub use primitives::d3::*;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
