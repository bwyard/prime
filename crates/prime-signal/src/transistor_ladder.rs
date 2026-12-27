//! The ladder of early analog synthesizers, with a bend in every stage.

use crate::ladder::{LadderOutput, LadderState, LadderTuning, ladder_tuning};

/// Transistor ladder: the low-pass of [`ladder_step`](crate::ladder_step), but each of its four stages bends.
///
/// In the analog filter each stage is a pair of transistors with a capacitor between them. What they let through is bent by tanh, both
/// what comes in from the stage before and what the stage loses. [`ladder_step`](crate::ladder_step) bends only what goes
/// into the first stage. Quiet sounds come out the same from both, and loud ones get more overtones here. Uses trapezoidal
/// integration and solves all four stages and the loop together, so the cutoff can move every sample.
///
/// # Math
///   y_n' = ω (tanh(y_n₋₁) − tanh(y_n)),  y₀ = input − k × y₄,  k = 4 × resonance
///   With h as in [`ladder_step`](crate::ladder_step) and b(x) = tanh(x) / x, for each stage:
///   y_n = ((1 − h) s_n + h b(y_n₋₁) y_n₋₁) / (1 − h + h b(y_n)),  s_n' = 2 y_n − s_n
///   Solved twice: with b of the charges s, and then with b of what that gave.
///
/// # Arguments
/// * `input` - An input of 1 is bent audibly, one of 0.1 hardly
/// * `resonance` - 0 is none. Above 1 the filter sings by itself, once it has heard something: a sine of 0.11 at 1.05 and
///   of 0.21 at 1.25
///
/// A stage that bends is slower, so the louder it sings, the flatter: with a cutoff of up to 5 kHz by 1.1 % at a resonance
/// of 1.05, 2 % at 1.1 and 4 % at 1.25. A cutoff times 1 + (resonance − 1) / 5 brings it within 0.2 % up to 1.1, and
/// within 1.3 % at 1.25.
///
/// A sine of 1 at 110 Hz through a cutoff of 1 kHz gets a third partial 21 dB below the first, a fifth 34 dB and a seventh
/// 46 dB below. From [`ladder_step`](crate::ladder_step) they are 25, 50 and 74 dB below. A constant input of
/// up to 3 comes out as it is within a second, where [`ladder_step`](crate::ladder_step) gives its tanh.
///
/// Resonance takes level away below the cutoff, by 1 / (1 + 4 × resonance) for quiet sounds. High up it is darker than an
/// analog one, as much as [`ladder_step`](crate::ladder_step).
///
/// Overtones above half the sample rate come back as false tones. The worst case is a loud, high tone with the filter wide
/// open. At 48 kHz with a cutoff of 20 kHz and no resonance, the loudest one below 10 kHz is this far below the loudest
/// partial that belongs there:
///
/// | sine of | level 1 | level 4 | level 4, [`ladder_step`](crate::ladder_step) |
/// |---|---|---|---|
/// | 1010 Hz | over 100 dB | 60 dB | over 100 dB |
/// | 2110 Hz | over 100 dB | 44 dB | 66 dB |
/// | 5010 Hz | 68 dB | 27 dB | 32 dB |
///
/// Where that is too loud, run it at a higher sample rate.
///
/// # Returns
/// `(output, new_state)` — thread `new_state` into the next call. With a cutoff of up to a quarter of the sample rate, no
/// output is above 1 or above the loudest input, whichever is more. Higher up a loud sound can go past that, but stays
/// below 40.
///
/// [`transistor_ladder_tuned_step`] is the same without working out the cutoff every time.
///
/// # Edge cases
/// * `cutoff` is clamped to [1 Hz, 0.49 × sample_rate], and `sample_rate` is at least 1
/// * `resonance` is clamped to [0, 1.25]
/// * An infinite `input` counts as the largest number there is
///
/// # Example
/// ```rust
/// use prime_signal::{transistor_ladder_step, LadderState};
/// let rest = LadderState::REST;
/// let settled = (0..4_800).fold(rest, |s, _| transistor_ladder_step(s, 0.8, 200.0, 0.0, 48_000.0).1);
/// let (out, _) = transistor_ladder_step(settled, 0.8, 200.0, 0.0, 48_000.0);
/// assert!((out.low_24 - 0.8).abs() < 1e-3);
/// ```
#[must_use]
pub fn transistor_ladder_step(
    state: LadderState,
    input: f32,
    cutoff: f32,
    resonance: f32,
    sample_rate: f32,
) -> (LadderOutput, LadderState) {
    transistor_ladder_tuned_step(state, input, ladder_tuning(cutoff, resonance, sample_rate))
}

/// [`transistor_ladder_step`] with a cutoff and resonance that [`ladder_tuning`] has worked out before.
///
/// Both ladders take the same tuning. This one works out tanh ten times for a sample, and
/// [`ladder_tuned_step`](crate::ladder_tuned_step) once.
///
/// # Returns
/// `(output, new_state)` — thread `new_state` into the next call. The tuning can change at any sample.
///
/// # Edge cases
/// Those of [`transistor_ladder_step`].
///
/// # Example
/// ```rust
/// use prime_signal::{ladder_tuning, transistor_ladder_step, transistor_ladder_tuned_step, LadderState};
/// let tuning = ladder_tuning(200.0, 0.5, 48_000.0);
/// assert_eq!(
///     transistor_ladder_tuned_step(LadderState::REST, 0.3, tuning),
///     transistor_ladder_step(LadderState::REST, 0.3, 200.0, 0.5, 48_000.0)
/// );
/// ```
#[must_use]
pub fn transistor_ladder_tuned_step(
    state: LadderState,
    input: f32,
    tuning: LadderTuning,
) -> (LadderOutput, LadderState) {
    let input = input.clamp(f32::MIN, f32::MAX);
    let stages = state.stages;
    let [s1, s2, s3, s4] = stages;
    let charges = [input - tuning.feedback * s4, s1, s2, s3, s4];
    let nearly = solve(stages, input, tuning, charges);
    let [_, y1, y2, y3, y4] = solve(stages, input, tuning, nearly);
    let output = LadderOutput {
        low_12: y2,
        low_24: y4,
    };
    let stages = [2.0 * y1 - s1, 2.0 * y2 - s2, 2.0 * y3 - s3, 2.0 * y4 - s4];
    (output, LadderState { stages })
}

/// How much of x its bend lets through: tanh(x) / x.
fn bend(x: f32) -> f32 {
    if x == 0.0 { 1.0 } else { x.tanh() / x }
}

/// What goes into the first stage and what comes out of each, if each bends as much as it does at `guess`.
///
/// No bend is below 0 or above 1, so nothing here divides by 0 or grows with a bad guess.
fn solve(stages: [f32; 4], input: f32, tuning: LadderTuning, guess: [f32; 5]) -> [f32; 5] {
    let LadderTuning {
        pass,
        hold,
        feedback,
        ..
    } = tuning;
    let [g0, g1, g2, g3, g4] = guess.map(|x| pass * bend(x));
    // Each output is a rest that its charges give, and a share of what goes into the first stage.
    let stage = |(rest, share): (f32, f32), before: f32, own: f32, charge: f32| {
        let around = (hold + own).recip();
        (
            (hold * charge + before * rest) * around,
            before * share * around,
        )
    };
    let [s1, s2, s3, s4] = stages;
    let first = stage((0.0, 1.0), g0, g1, s1);
    let second = stage(first, g1, g2, s2);
    let third = stage(second, g2, g3, s3);
    let fourth = stage(third, g3, g4, s4);
    let into = (input - feedback * fourth.0) / (1.0 + feedback * fourth.1);
    let output = |(rest, share): (f32, f32)| rest + share * into;
    [
        into,
        output(first),
        output(second),
        output(third),
        output(fourth),
    ]
}
