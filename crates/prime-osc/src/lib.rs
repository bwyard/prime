//! prime-osc — Oscillators and envelopes.
//!
//! All public functions are LOAD + COMPUTE. No STORE. No JUMP.
//! State threads forward as an explicit parameter. Same inputs → same output.

#![forbid(unsafe_code)]

mod adsr;
mod band_limited;
mod curve;
mod lfo;
mod note;
mod sync;
#[cfg(test)]
mod test_support;

pub use adsr::{
    AdsrParams, AdsrStage, AdsrState, adsr_curve_step, adsr_level, adsr_restart, adsr_step,
};
pub use band_limited::{centered_pulse_step, jump_rounding, pulse_step, saw_step, triangle_step};
pub use curve::{exp_curve, glide};
pub use lfo::{lfo_cosine, lfo_sawtooth, lfo_sine, lfo_square, lfo_triangle, osc_step};
pub use note::{freq_to_note, note_to_freq, semitones_to_ratio};
pub use sync::{sync_pulse_step, sync_saw_step};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
