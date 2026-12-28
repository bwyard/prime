//! What is struck and then dies away.

use std::f32::consts::{LN_10, PI};

/// The power of e that a fade of this length comes to in `dt` seconds.
fn fade_exponent(length: f32, dt: f32) -> f32 {
    if dt > 0.0 {
        if length > 0.0 {
            -3.0 * LN_10 * (dt / length)
        } else {
            f32::NEG_INFINITY
        }
    } else {
        0.0
    }
}

/// What is left after `dt` seconds of a sound that takes `length` seconds to fade by 60 dB, to a thousandth.
///
/// It loses the same share in equal times, so multiply by it again and again. Give the time of one sample to fade every
/// sample, or the time of a delay line to fade every time round.
///
/// # Math
///   y = 10^(−3 × dt / length)
///
/// After a third of the length a tenth is left (−20 dB), and after half of it 3% (−30 dB).
///
/// # Arguments
/// * `length` - Seconds until it is 60 dB softer
/// * `dt` - Seconds that go by
///
/// # Edge cases
/// * `dt <= 0` → 1, all of it
/// * `length <= 0` → 0, nothing
/// * For one sample of a long fade it is so close to 1 that rounding counts: a fade of a minute can be 2% too long or
///   short, and a longer one more
///
/// # Example
/// ```rust
/// use prime_signal::fade_factor;
/// assert!((fade_factor(3.0, 1.0) - 0.1).abs() < 1e-6);
/// let each_sample = fade_factor(0.5, 1.0 / 48_000.0);
/// let after_half_a_second = (0..24_000).fold(1.0, |level, _| level * each_sample);
/// assert!((after_half_a_second - 0.001_f32).abs() < 1e-5);
/// ```
#[must_use]
pub fn fade_factor(length: f32, dt: f32) -> f32 {
    fade_exponent(length, dt).exp()
}

/// State of [`ring_step`]. Thread it forward from sample to sample.
///
/// `sine.hypot(cosine)` is how loud it rings now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingState {
    /// What is heard.
    pub sine: f32,
    /// The same tone a quarter of a turn ahead. A hit goes in here.
    pub cosine: f32,
}

impl RingState {
    /// Nothing has been struck yet.
    pub const REST: Self = Self {
        sine: 0.0,
        cosine: 0.0,
    };
}

/// One tone that rings when it is struck and then dies away, as one of the many in a bell, a bar or a drum.
///
/// # Math
///   turn = 2π × freq / sample_rate,  r = 10^(−3 / (seconds × sample_rate))
///   sine' = r × (sine × cos(turn) + (cosine + input) × sin(turn))
///   cosine' = r × ((cosine + input) × cos(turn) − sine × sin(turn))
///   After one input of 1:  y(t) = sin(2π × freq × t) × 10^(−3t / seconds)
///
/// It starts at 0, so a hit does not click. A hit while it rings adds to what is there.
///
/// # Arguments
/// * `input` - The hit: one sample of 1 rings with a level of 1. Sound can go in as well, and makes it ring along. A tone
///   at `freq` that goes on gets louder until it is about `0.07 × seconds × sample_rate` times as loud as it went in
/// * `freq` - Its pitch in Hz
/// * `seconds` - How long it takes to fade by 60 dB
///
/// # Returns
/// `(output, new_state)` — thread `new_state` into the next call.
///
/// [`ring_tuned_step`] is the same without working out the pitch and length every time.
///
/// # Edge cases
/// * `freq` is clamped to [0, 0.49 × sample_rate], and `sample_rate` is at least 1
/// * `seconds <= 0` → silent
/// * Pitch and length can change at any sample. It never gets louder by that
/// * A ring of a minute can be 2% too long or short, because of rounding, and a longer one more. For a tone without an
///   end, take a sine from its phase
///
/// # Example
/// ```rust
/// use prime_signal::{ring_step, RingState};
/// // Struck once. A quarter of a turn later it is at its highest.
/// let (_, struck) = ring_step(RingState::REST, 1.0, 100.0, 2.0, 48_000.0);
/// let ringing = (1..120).fold(struck, |s, _| ring_step(s, 0.0, 100.0, 2.0, 48_000.0).1);
/// let (out, _) = ring_step(ringing, 0.0, 100.0, 2.0, 48_000.0);
/// assert!((out - 0.991).abs() < 1e-3);
/// ```
#[must_use]
pub fn ring_step(
    state: RingState,
    input: f32,
    freq: f32,
    seconds: f32,
    sample_rate: f32,
) -> (f32, RingState) {
    ring_tuned_step(state, input, ring_tuning(freq, seconds, sample_rate))
}

/// Pitch and length of a ringing tone, worked out by [`ring_tuning`] for [`ring_tuned_step`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingTuning {
    /// What each part loses of itself in one sample, 1 − r × cos(turn).
    pub lost: f32,
    /// What it takes over from the other part, r × sin(turn).
    pub taken: f32,
}

/// Works out pitch and length once, for as many samples as they stay the same.
///
/// # Math
///   lost = (1 − r) + 2r × sin²(turn / 2),  which is 1 − r × cos(turn) without its rounding errors
///   taken = r × sin(turn)
///
/// # Edge cases
/// Those of [`ring_step`].
///
/// # Example
/// ```rust
/// use prime_signal::{ring_step, ring_tuned_step, ring_tuning, RingState};
/// let tuning = ring_tuning(440.0, 1.5, 48_000.0);
/// assert_eq!(
///     ring_tuned_step(RingState::REST, 1.0, tuning),
///     ring_step(RingState::REST, 1.0, 440.0, 1.5, 48_000.0)
/// );
/// ```
#[must_use]
pub fn ring_tuning(freq: f32, seconds: f32, sample_rate: f32) -> RingTuning {
    let sample_rate = sample_rate.max(1.0);
    let half_turn = PI * (freq.max(0.0) / sample_rate).min(0.49);
    let fade = fade_exponent(seconds, sample_rate.recip());
    let left = fade.exp();
    let (sine, cosine) = half_turn.sin_cos();
    RingTuning {
        lost: 2.0 * left * sine * sine - fade.exp_m1(),
        taken: 2.0 * left * sine * cosine,
    }
}

/// [`ring_step`] with a pitch and length that [`ring_tuning`] has worked out before.
///
/// # Returns
/// `(output, new_state)` — thread `new_state` into the next call. The tuning can change at any sample.
///
/// # Example
/// ```rust
/// use prime_signal::{ring_tuned_step, ring_tuning, RingState};
/// let tuning = ring_tuning(440.0, 1.0, 48_000.0);
/// let struck = ring_tuned_step(RingState::REST, 1.0, tuning).1;
/// let end = (1..48_000).fold(struck, |s, _| ring_tuned_step(s, 0.0, tuning).1);
/// assert!((end.sine.hypot(end.cosine) - 0.001).abs() < 1e-5);
/// ```
#[must_use]
pub fn ring_tuned_step(state: RingState, input: f32, tuning: RingTuning) -> (f32, RingState) {
    let RingState { sine, cosine } = state;
    let RingTuning { lost, taken } = tuning;
    let struck = cosine + input;
    let next = RingState {
        sine: sine - lost * sine + taken * struck,
        cosine: struck - lost * struck - taken * sine,
    };
    (sine, next)
}
