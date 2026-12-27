//! The filter of early analog synthesizers.

/// The highest resonance. The filter sings by itself above 1.
pub(crate) const MOST_RESONANCE: f32 = 1.25;

/// State of [`ladder_step`]. Thread it forward from sample to sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LadderState {
    /// Charge of the four stages, in the order the sound goes through them.
    pub stages: [f32; 4],
}

impl LadderState {
    /// A filter that has heard nothing yet.
    pub const REST: Self = Self { stages: [0.0; 4] };
}

/// The two outputs of [`ladder_step`], both from the same input sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LadderOutput {
    /// After two stages: 12 dB per octave.
    pub low_12: f32,
    /// After all four stages: 24 dB per octave.
    pub low_24: f32,
}

/// Ladder filter: a resonant low-pass of 24 dB per octave, with what is left after 12 dB next to it.
///
/// Four one-pole low-passes in a row, and what comes out goes back to the front upside down. Uses trapezoidal
/// integration and solves the loop, so it stays in tune while the cutoff moves every sample. What goes into the first
/// stage is bent by tanh. That gives loud sounds the warmth of the analog ones, and keeps the resonance from growing
/// without end.
///
/// # Math
///   g = tan(π × cutoff / sample_rate),  h = g / (1 + g),  k = 4 × resonance
///   s = (h³ s1 + h² s2 + h s3 + s4) / (1 + g)
///   u = tanh((input − k × s) / (1 + k × h⁴))
///   each stage:  v = h × (x − s_n),  y = v + s_n,  s_n' = y + v
///
/// # Arguments
/// * `input` - An input of 1 is bent audibly, one of 0.1 hardly
/// * `resonance` - 0 is none. Above 1 the filter sings at the cutoff by itself, once it has heard something: a sine of
///   0.11 at 1.05 and of 0.21 at 1.25. The closer to 1, the slower it gets there, and at 1 it still fades out
///
/// Resonance takes level away below the cutoff, by 1 / (1 + 4 × resonance) for quiet sounds.
///
/// High up it is darker than an analog one, as every filter of this kind: it treats a frequency f as
/// tan(π × f / sample_rate) × sample_rate / π. With a cutoff of 1 kHz at 48 kHz, that takes another 0.7 dB at 4 kHz, 3 dB
/// at 8 kHz and 17 dB at 16 kHz.
///
/// # Returns
/// `(output, new_state)` — thread `new_state` into the next call. With a cutoff of up to a quarter of the sample rate,
/// no output is above 1.
///
/// [`ladder_tuned_step`] is the same without working out the cutoff every time.
///
/// # Edge cases
/// * `cutoff` is clamped to [1 Hz, 0.49 × sample_rate], and `sample_rate` is at least 1
/// * `resonance` is clamped to [0, 1.25]
///
/// # Example
/// ```rust
/// use prime_signal::{ladder_step, LadderState};
/// let settled = (0..4_800).fold(LadderState::REST, |s, _| ladder_step(s, 0.1, 200.0, 0.0, 48_000.0).1);
/// let (out, _) = ladder_step(settled, 0.1, 200.0, 0.0, 48_000.0);
/// assert!((out.low_24 - 0.1_f32.tanh()).abs() < 1e-3);
/// ```
#[must_use]
pub fn ladder_step(
    state: LadderState,
    input: f32,
    cutoff: f32,
    resonance: f32,
    sample_rate: f32,
) -> (LadderOutput, LadderState) {
    ladder_tuned_step(state, input, ladder_tuning(cutoff, resonance, sample_rate))
}

/// Cutoff and resonance of a ladder, worked out by [`ladder_tuning`] for [`ladder_tuned_step`].
///
/// The names in brackets are those of the math of [`ladder_step`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LadderTuning {
    /// How much of a change each stage lets through in one sample (h).
    pub pass: f32,
    /// How much of what a stage holds counts for the loop (1 / (1 + g)).
    pub hold: f32,
    /// How much goes back to the front (k).
    pub feedback: f32,
    /// What the loop leaves of the input (1 / (1 + k × h⁴)).
    pub share: f32,
}

/// Works out cutoff and resonance once, for as many samples as they stay the same.
///
/// This is the slow part of [`ladder_step`]. A cutoff that moves can be worked out every 16 or 32 samples.
///
/// # Edge cases
/// Those of [`ladder_step`]. A sample rate below 1 is treated as 1.
///
/// # Example
/// ```rust
/// use prime_signal::{ladder_step, ladder_tuned_step, ladder_tuning, LadderState};
/// let tuning = ladder_tuning(200.0, 0.5, 48_000.0);
/// assert_eq!(
///     ladder_tuned_step(LadderState::REST, 0.3, tuning),
///     ladder_step(LadderState::REST, 0.3, 200.0, 0.5, 48_000.0)
/// );
/// ```
#[must_use]
pub fn ladder_tuning(cutoff: f32, resonance: f32, sample_rate: f32) -> LadderTuning {
    let sample_rate = sample_rate.max(1.0);
    let cutoff = cutoff.max(1.0).min(0.49 * sample_rate);
    let g = (std::f32::consts::PI * cutoff / sample_rate).tan();
    let hold = (1.0 + g).recip();
    let pass = g * hold;
    let feedback = 4.0 * resonance.clamp(0.0, MOST_RESONANCE);
    LadderTuning {
        pass,
        hold,
        feedback,
        share: (1.0 + feedback * pass * pass * pass * pass).recip(),
    }
}

/// [`ladder_step`] with a cutoff and resonance that [`ladder_tuning`] has worked out before.
///
/// # Returns
/// `(output, new_state)` — thread `new_state` into the next call. The tuning can change at any sample.
///
/// # Example
/// ```rust
/// use prime_signal::{ladder_tuned_step, ladder_tuning, LadderState};
/// let tuning = ladder_tuning(200.0, 0.0, 48_000.0);
/// let settled = (0..4_800).fold(LadderState::REST, |s, _| ladder_tuned_step(s, 0.1, tuning).1);
/// assert!((ladder_tuned_step(settled, 0.1, tuning).0.low_24 - 0.1_f32.tanh()).abs() < 1e-3);
/// ```
#[must_use]
pub fn ladder_tuned_step(
    state: LadderState,
    input: f32,
    tuning: LadderTuning,
) -> (LadderOutput, LadderState) {
    let LadderTuning {
        pass,
        hold,
        feedback,
        share,
    } = tuning;
    let [s1, s2, s3, s4] = state.stages;
    let stored = (((pass * s1 + s2) * pass + s3) * pass + s4) * hold;
    let into = ((input - feedback * stored) * share).tanh();
    let stage = |x: f32, s: f32| {
        let v = pass * (x - s);
        (v + s, 2.0 * v + s)
    };
    let (y1, s1) = stage(into, s1);
    let (y2, s2) = stage(y1, s2);
    let (y3, s3) = stage(y2, s3);
    let (y4, s4) = stage(y3, s4);
    let output = LadderOutput {
        low_12: y2,
        low_24: y4,
    };
    let stages = [s1, s2, s3, s4];
    (output, LadderState { stages })
}
