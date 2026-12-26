//! The filter of early analog synthesizers.

/// The highest resonance. The filter sings by itself from 1.
const MOST_RESONANCE: f32 = 1.25;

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
/// * `resonance` - 0 is none. From 1 the filter sings at the cutoff by itself, once it has heard something
///
/// Resonance takes level away below the cutoff, by 1 / (1 + 4 × resonance) for quiet sounds.
///
/// # Returns
/// `(output, new_state)` — thread `new_state` into the next call. With a cutoff of up to a quarter of the sample rate,
/// no output is above 1.
///
/// # Edge cases
/// * `cutoff` is clamped to [1 Hz, 0.49 × sample_rate]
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
    let cutoff = cutoff.min(0.49 * sample_rate).max(1.0);
    let g = (std::f32::consts::PI * cutoff / sample_rate).tan();
    let h = g / (1.0 + g);
    let k = 4.0 * resonance.clamp(0.0, MOST_RESONANCE);
    let [s1, s2, s3, s4] = state.stages;
    let stored = (((h * s1 + s2) * h + s3) * h + s4) / (1.0 + g);
    let into = ((input - k * stored) / (1.0 + k * h * h * h * h)).tanh();
    let stage = |x: f32, s: f32| {
        let v = h * (x - s);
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
