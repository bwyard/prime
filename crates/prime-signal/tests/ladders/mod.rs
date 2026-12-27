//! What the tests of the ladders with [`LadderState`] share.

use prime_signal::{LadderOutput, LadderState};
use std::f64::consts::{PI, TAU};

pub const RATE: f32 = 48_000.0;

/// `ladder_step`, or one that is called the same way.
pub type Step = fn(LadderState, f32, f32, f32, f32) -> (LadderOutput, LadderState);

pub fn heard(
    step: Step,
    input: impl Fn(u32) -> f32,
    cutoff: f32,
    resonance: f32,
    samples: u32,
) -> Vec<LadderOutput> {
    (0..samples)
        .scan(LadderState::REST, |state, n| {
            let (output, next) = step(*state, input(n), cutoff, resonance, RATE);
            *state = next;
            Some(output)
        })
        .collect()
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the filters take f32 samples"
)]
pub fn sine(hz: f64, level: f64) -> impl Fn(u32) -> f32 {
    move |n| (level * (TAU * (hz * f64::from(n) / 48_000.0).fract()).sin()) as f32
}

/// How much louder a quiet sine comes out, once the filter has settled.
fn gain(step: Step, hz: f64, cutoff: f32, resonance: f32, pick: fn(&LadderOutput) -> f32) -> f64 {
    let level = 1e-3;
    let power: f64 = heard(step, sine(hz, level), cutoff, resonance, 48_000)
        .iter()
        .skip(24_000)
        .map(|out| f64::from(pick(out)).powi(2))
        .sum();
    (2.0 * power / 24_000.0).sqrt() / level
}

/// The same on paper: four stages of 1 / (1 + iw) in a loop, where w is bent as the integration bends it.
fn on_paper(hz: f64, cutoff: f64, resonance: f64, stages: i32) -> f64 {
    let warped = |hz: f64| (PI * hz / 48_000.0).tan();
    let w = warped(hz) / warped(cutoff);
    let (size, turn) = ((1.0 + w * w).sqrt().recip(), -w.atan());
    let k = 4.0 * resonance;
    let loop_size = k * size.powi(4);
    let round = (1.0 + loop_size * (4.0 * turn).cos()).hypot(loop_size * (4.0 * turn).sin());
    size.powi(stages) / round
}

/// Fails unless a quiet sound is filtered as on paper, at both outputs.
pub fn check_quiet_sounds(step: Step) {
    for (cutoff, resonance) in [(1_000.0, 0.0), (1_000.0, 0.5), (300.0, 0.9), (9_000.0, 0.7)] {
        for hz in [50.0, 300.0, 900.0, 1_000.0, 2_000.0, 8_000.0] {
            for (stages, pick) in [
                (2, (|out| out.low_12) as fn(&LadderOutput) -> f32),
                (4, |out| out.low_24),
            ] {
                let (heard, paper) = (
                    gain(step, hz, cutoff, resonance, pick),
                    on_paper(hz, f64::from(cutoff), f64::from(resonance), stages),
                );
                assert!(
                    (heard - paper).abs() < 0.005 * paper + 2e-5,
                    "{hz} Hz through {cutoff}, {resonance}, {stages} stages: {heard}, not {paper}"
                );
            }
        }
    }
}

/// Fails unless each octave above the cutoff is 24 dB softer, and 12 dB after two stages.
pub fn check_slopes(step: Step) {
    let fall = |pick| {
        20.0 * (gain(step, 2_000.0, 100.0, 0.0, pick) / gain(step, 1_000.0, 100.0, 0.0, pick))
            .log10()
    };
    let (four, two) = (fall(|out| out.low_24), fall(|out| out.low_12));
    assert!(
        (-26.0..-23.0).contains(&four) && (-13.0..-11.5).contains(&two),
        "{four} {two}"
    );
}

/// What is left of a click after a second, for another one.
pub fn ring(step: Step, cutoff: f32, resonance: f32) -> Vec<f32> {
    let click = |n| if n == 0 { 1.0 } else { 0.0 };
    heard(step, click, cutoff, resonance, 96_000)
        .iter()
        .skip(48_000)
        .map(|out| out.low_24)
        .collect()
}

pub fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |most, x| most.max(x.abs()))
}

/// Fails unless it sings as loud after a click as `ladder_step` says.
pub fn check_loudness(step: Step) {
    for (resonance, level) in [(1.05, 0.11), (1.25, 0.21)] {
        for cutoff in [110.0, 1_000.0, 5_000.0] {
            let sung = loudest(&ring(step, cutoff, resonance));
            assert!(
                (sung - level).abs() < 0.01,
                "{sung} at {resonance} and {cutoff} Hz"
            );
        }
    }
}

pub fn check_strange_sample_rates(step: Step) {
    for rate in [0.0, -48_000.0, 1.0, f32::NAN] {
        let (output, next) = step(LadderState::REST, 1.0, 1_000.0, 1.0, rate);
        assert!(output.low_12.is_finite() && output.low_24.is_finite());
        assert!(next.stages.iter().all(|stage| stage.is_finite()), "{rate}");
    }
}

/// Cycles per second of a sound of one second, from the first to the last time that it rises through 0.
pub fn pitch(sound: &[f32]) -> f32 {
    let rises: Vec<f32> = sound
        .iter()
        .zip(sound.iter().skip(1))
        .enumerate()
        .filter(|(_, (before, now))| **before < 0.0 && **now >= 0.0)
        .map(|(n, (before, now))| n as f32 + before / (before - now))
        .collect();
    match rises[..] {
        [first, .., last] => (rises.len() - 1) as f32 * RATE / (last - first),
        _ => 0.0,
    }
}
