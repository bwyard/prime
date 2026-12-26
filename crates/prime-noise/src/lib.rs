//! prime-noise — Noise functions: value noise, Perlin, FBM, Worley, Simplex, domain warp.
//!
//! All public functions are pure (LOAD + COMPUTE only). No `&mut`, no side effects,
//! no hidden state. Same inputs always produce the same output.
//!
//! # Temporal Assembly Model
//! Every function follows the temporal assembly thesis:
//! - **LOAD** — read function parameters
//! - **COMPUTE** — pure math
//!
//! STORE (`&mut`) and JUMP (mutating loops) do not exist here.

#![forbid(unsafe_code)]

mod curl;
mod fbm;
mod gradient;
mod hash;
mod perlin;
mod simplex;
#[cfg(test)]
mod test_support;
mod value;
mod warp;
mod worley;

pub use curl::{curl_2d, curl_3d};
pub use fbm::{fbm_2d, fbm_3d};
pub use perlin::{perlin_2d, perlin_3d};
pub use simplex::{simplex_2d, simplex_3d};
pub use value::{value_noise_2d, value_noise_3d};
pub use warp::{domain_warp_2d, domain_warp_3d};
pub use worley::worley_2d;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
