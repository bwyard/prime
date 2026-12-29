//! The filter of the best known acid bass.

use crate::ladder::MOST_RESONANCE;

/// The feedback at which it sings.
const SINGS: f32 = 17.0;

/// State of [`diode_ladder_step`]. Thread it forward from sample to sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiodeLadderState {
    /// Charge of the four stages, in the order the sound goes through them.
    pub stages: [f32; 4],
}

impl DiodeLadderState {
    /// A filter that has heard nothing yet.
    pub const REST: Self = Self { stages: [0.0; 4] };
}

/// Diode ladder: a resonant low-pass of 24 dB per octave, softer around its cutoff than [`ladder_step`](crate::ladder_step).
///
/// Four capacitors with diodes between them. A diode does not keep one stage apart from the next, so each is pulled by
/// both of its neighbours. The first capacitor is half as big as the others. What comes out goes back to the front upside
/// down. Uses trapezoidal integration and solves all four together, so it stays in tune while the cutoff moves every
/// sample. What goes into the first stage is bent by tanh, which keeps the resonance from growing without end.
///
/// # Math
///   y₁' = 2 (u − y₁ + y₂),  y₂' = y₁ − 2 y₂ + y₃,  y₃' = y₂ − 2 y₃ + y₄,  y₄' = y₃ − 2 y₄
///   u = tanh(input − k × y₄),  k = 17 × resonance
///   For quiet sounds:  y₄ / input = 1 / (½ s⁴ + 4 s³ + 10 s² + 8 s + 1 + k),  where the cutoff is at s = i √2
///
/// # Arguments
/// * `input` - An input of 1 is bent audibly, one of 0.1 hardly
/// * `cutoff` - The pitch at which it sings. Without resonance the sound is about 25 dB softer there
/// * `resonance` - 0 is none. From 1 the filter sings at the cutoff by itself, once it has heard something
///
/// Resonance takes level away below the cutoff, by 1 / (1 + 17 × resonance) for quiet sounds. Multiply by the inverse to
/// keep the lows as loud.
///
/// # Returns
/// `(output, new_state)` — thread `new_state` into the next call.
///
/// [`diode_ladder_tuned_step`] is the same without working out the cutoff every time.
///
/// # Edge cases
/// * `cutoff` is clamped to [1 Hz, 0.49 × sample_rate], and `sample_rate` is at least 1
/// * `resonance` is clamped to [0, 1.25]
///
/// # Example
/// ```rust
/// use prime_signal::{diode_ladder_step, DiodeLadderState};
/// let rest = DiodeLadderState::REST;
/// let settled = (0..48_000).fold(rest, |s, _| diode_ladder_step(s, 0.1, 200.0, 0.0, 48_000.0).1);
/// let (out, _) = diode_ladder_step(settled, 0.1, 200.0, 0.0, 48_000.0);
/// assert!((out - 0.1_f32.tanh()).abs() < 1e-3);
/// ```
#[must_use]
pub fn diode_ladder_step(
    state: DiodeLadderState,
    input: f32,
    cutoff: f32,
    resonance: f32,
    sample_rate: f32,
) -> (f32, DiodeLadderState) {
    diode_ladder_tuned_step(
        state,
        input,
        diode_ladder_tuning(cutoff, resonance, sample_rate),
    )
}

/// Cutoff and resonance of a diode ladder, worked out by [`diode_ladder_tuning`] for [`diode_ladder_tuned_step`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiodeLadderTuning {
    /// How much each stage takes over in one sample of what is in front of it, once those behind it are solved.
    pub pass: [f32; 4],
    /// How much of its own charge counts next to that, in the first stage and in the others.
    pub hold: [f32; 2],
    /// How much goes back to the front (k).
    pub feedback: f32,
    /// What the loop leaves of the input.
    pub share: f32,
}

/// Works out cutoff and resonance once, for as many samples as they stay the same.
///
/// This is the slow part of [`diode_ladder_step`]. A cutoff that moves can be worked out every 16 or 32 samples.
///
/// # Edge cases
/// Those of [`diode_ladder_step`]. A sample rate below 1 is treated as 1.
///
/// # Example
/// ```rust
/// use prime_signal::{diode_ladder_step, diode_ladder_tuned_step, diode_ladder_tuning, DiodeLadderState};
/// let tuning = diode_ladder_tuning(200.0, 0.5, 48_000.0);
/// assert_eq!(
///     diode_ladder_tuned_step(DiodeLadderState::REST, 0.3, tuning),
///     diode_ladder_step(DiodeLadderState::REST, 0.3, 200.0, 0.5, 48_000.0)
/// );
/// ```
#[must_use]
pub fn diode_ladder_tuning(cutoff: f32, resonance: f32, sample_rate: f32) -> DiodeLadderTuning {
    let sample_rate = sample_rate.max(1.0);
    let cutoff = cutoff.max(1.0).min(0.49 * sample_rate);
    // It sings at √2 times the pace of a stage.
    let pace =
        (std::f32::consts::PI * cutoff / sample_rate).tan() * std::f32::consts::FRAC_1_SQRT_2;
    let around = 1.0 + 2.0 * pace;
    let fourth = pace / around;
    let third = pace / (around - pace * fourth);
    let second = pace / (around - pace * third);
    let first = 2.0 * pace / (1.0 + 2.0 * pace * (1.0 - second));
    let feedback = SINGS * resonance.clamp(0.0, MOST_RESONANCE);
    DiodeLadderTuning {
        pass: [first, second, third, fourth],
        hold: [0.5 / pace, 1.0 / pace],
        feedback,
        share: (1.0 + feedback * first * second * third * fourth).recip(),
    }
}

/// [`diode_ladder_step`] with a cutoff and resonance that [`diode_ladder_tuning`] has worked out before.
///
/// # Returns
/// `(output, new_state)` — thread `new_state` into the next call. The tuning can change at any sample.
///
/// # Example
/// ```rust
/// use prime_signal::{diode_ladder_tuned_step, diode_ladder_tuning, DiodeLadderState};
/// let tuning = diode_ladder_tuning(200.0, 0.0, 48_000.0);
/// let settled = (0..48_000).fold(DiodeLadderState::REST, |s, _| diode_ladder_tuned_step(s, 0.1, tuning).1);
/// assert!((diode_ladder_tuned_step(settled, 0.1, tuning).0 - 0.1_f32.tanh()).abs() < 1e-3);
/// ```
#[must_use]
pub fn diode_ladder_tuned_step(
    state: DiodeLadderState,
    input: f32,
    tuning: DiodeLadderTuning,
) -> (f32, DiodeLadderState) {
    let DiodeLadderTuning {
        pass: [p1, p2, p3, p4],
        hold: [hold_first, hold],
        feedback,
        share,
    } = tuning;
    let [s1, s2, s3, s4] = state.stages;
    // From the last stage to the first: each is its rest, and its pass times the one in front of it.
    let r4 = p4 * hold * s4;
    let r3 = p3 * (hold * s3 + r4);
    let r2 = p2 * (hold * s2 + r3);
    let r1 = p1 * (hold_first * s1 + r2);
    let stored = ((r1 * p2 + r2) * p3 + r3) * p4 + r4;
    let into = ((input - feedback * stored) * share).tanh();

    let y1 = p1 * into + r1;
    let y2 = p2 * y1 + r2;
    let y3 = p3 * y2 + r3;
    let y4 = p4 * y3 + r4;
    let stages = [2.0 * y1 - s1, 2.0 * y2 - s2, 2.0 * y3 - s3, 2.0 * y4 - s4];
    (y4, DiodeLadderState { stages })
}
