//! prime-signal — Signal processing for game feel and real-time systems.
//!
//! # Modules
//! - [`smoothdamp`] — critically damped spring (camera follow, UI animation)
//! - [`spring`] — Hooke spring with damping (oscillating follow)
//! - [`low_pass`] — exponential low-pass filter (smooth noisy input)
//! - [`high_pass`] — exponential high-pass filter (isolate fast changes)
//! - [`svf_step`] — resonant state-variable filter (audio)
//! - [`ladder_step`] — resonant ladder low-pass, as in analog synthesizers (audio)
//! - [`diode_ladder_step`] — the ladder of an acid bass, whose stages pull at each other (audio)
//! - [`transistor_ladder_step`] — the ladder low-pass with a bend in each of its four stages (audio)
//! - [`delay_read`] — a delay line read between two samples (audio)
//! - [`fold_step`] and [`soft_limit`] — a wave folder and a soft limiter (audio)
//! - [`deadzone`] — axis deadzone and response curve (gamepad input)

#![forbid(unsafe_code)]

mod deadzone;
mod delay;
mod diode_ladder;
mod filter;
mod follow;
mod ladder;
mod shape;
#[cfg(test)]
mod test_support;
mod transistor_ladder;

pub use deadzone::deadzone;
pub use delay::delay_read;
pub use diode_ladder::{
    DiodeLadderState, DiodeLadderTuning, diode_ladder_step, diode_ladder_tuned_step,
    diode_ladder_tuning,
};
pub use filter::{
    SvfOutput, SvfState, high_pass, low_pass, low_pass_coefficient, low_pass_step, svf_step,
};
pub use follow::{smoothdamp, smoothdamp_vec2, smoothdamp_vec3, spring, spring_vec2, spring_vec3};
pub use ladder::{
    LadderOutput, LadderState, LadderTuning, ladder_step, ladder_tuned_step, ladder_tuning,
};
pub use shape::{fold_step, soft_limit};
pub use transistor_ladder::{transistor_ladder_step, transistor_ladder_tuned_step};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
