//! prime-signal — Signal processing for game feel and real-time systems.
//!
//! # Modules
//! - [`smoothdamp`] — critically damped spring (camera follow, UI animation)
//! - [`spring`] — Hooke spring with damping (oscillating follow)
//! - [`low_pass`] — exponential low-pass filter (smooth noisy input)
//! - [`high_pass`] — exponential high-pass filter (isolate fast changes)
//! - [`svf_step`] — resonant state-variable filter (audio)
//! - [`deadzone`] — axis deadzone and response curve (gamepad input)

#![forbid(unsafe_code)]

mod deadzone;
mod filter;
mod follow;
#[cfg(test)]
mod test_support;

pub use deadzone::deadzone;
pub use filter::{SvfOutput, SvfState, high_pass, low_pass, svf_step};
pub use follow::{smoothdamp, smoothdamp_vec2, smoothdamp_vec3, spring, spring_vec2, spring_vec3};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
