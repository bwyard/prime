//! Hard sync: a wave that a slower one starts again, without the false tones that its jumps bring.

use crate::band_limited::{blep_residual, phase_step, poly_blep, turn};

/// Phase and step of the slow wave, and how many turns of the fast one fit into one of it.
struct Synced {
    next: f32,
    step: f32,
    ratio: f32,
    /// Turns of the fast wave since it was started again.
    along: f32,
}

impl Synced {
    fn advance(phase: f32, freq: f32, ratio: f32, sample_rate: f32) -> Self {
        let step = phase_step(freq, sample_rate);
        let next = turn(phase + step);
        let ratio = ratio.max(1.0).min(0.5 / step.max(f32::EPSILON));
        Self {
            next,
            step,
            ratio,
            along: next * ratio,
        }
    }

    /// Number of the last turn of the fast wave, counted from 0.
    fn last(&self) -> f32 {
        self.ratio.ceil() - 1.0
    }

    /// How far that turn gets, more than 0 and at most 1.
    fn end(&self) -> f32 {
        self.ratio - self.last()
    }

    /// Rounds off upward jumps of height 2, which are `at` in every turn of the fast wave from `first` to `last`.
    fn rounding(&self, at: f32, first: f32, last: f32) -> f32 {
        let Self { ratio, along, .. } = *self;
        let step = self.step * ratio;
        if step <= 0.0 || first > last {
            return 0.0;
        }
        // Counted in whole turns, so that rounding cannot add or lose a jump.
        let behind = (along - at).floor();
        let ahead = behind + 1.0;
        let near = |distance: f32| blep_residual(distance / step);
        let within = |turn: f32, distance: f32| {
            if (first..=last).contains(&turn) {
                near(distance)
            } else {
                0.0
            }
        };
        // Those in this turn of the slow wave, the first of its next turn, and the last of the one before.
        within(ahead, ahead + at - along) + near(ratio - along + first + at)
            - within(behind, along - behind - at)
            - near(along + ratio - last - at)
    }

    /// Rounds off the upward jump of height 2 where the slow wave starts the fast one again.
    fn rounding_at_start(&self) -> f32 {
        poly_blep(self.next, self.step)
    }
}

/// Sawtooth with hard sync: one at `ratio` times the pitch that starts again with every turn of the pitch itself.
///
/// The pitch stays, and `ratio` moves the overtones. Turning it while the note sounds gives the known sync sweep.
///
/// # Math
///   d = freq / sample_rate,  new_phase = frac(phase + d),  p = new_phase × ratio
///   y = 2 × frac(p) − 1, with every jump rounded off as in [`saw_step`](crate::saw_step), less its mean
///
/// The last turn only gets to `e = ratio − ⌈ratio⌉ + 1`, so the jump at the start has the height 2e, and the mean is
/// (e² − e) / ratio.
///
/// # Returns
/// `(sample, new_phase)` — thread `new_phase` into the next call.
///
/// # Edge cases
/// * `freq < 0` → treated as 0; `freq` above half the sample rate → treated as half
/// * `ratio < 1` → treated as 1, which is [`saw_step`](crate::saw_step)
/// * `ratio × freq` above half the sample rate → treated as half. High up, false tones become as loud as overtones:
///   at 48 kHz, stay below about 9 kHz, where the loudest is still 40 dB below the loudest overtone
///
/// # Example
/// ```rust
/// // Half a turn of the pitch is one and a quarter of the saw.
/// let (y, next) = prime_osc::sync_saw_step(0.49, 480.0, 2.5, 48_000.0);
/// assert!((next - 0.5).abs() < 1e-6);
/// assert!((y + 0.4).abs() < 1e-4);
/// ```
#[must_use]
pub fn sync_saw_step(phase: f32, freq: f32, ratio: f32, sample_rate: f32) -> (f32, f32) {
    let synced = Synced::advance(phase, freq, ratio, sample_rate);
    let end = synced.end();
    let mean = (end * end - end) / synced.ratio;
    let plain = 2.0 * synced.along.fract() - 1.0;
    let rounding = synced.rounding(0.0, 1.0, synced.last()) + end * synced.rounding_at_start();
    (plain - rounding - mean, synced.next)
}

/// Pulse wave with hard sync: one at `ratio` times the pitch that starts again with every turn of the pitch itself.
///
/// # Math
///   d = freq / sample_rate,  new_phase = frac(phase + d),  p = new_phase × ratio
///   y = square(frac(p), width), with every jump rounded off as in [`pulse_step`](crate::pulse_step)
///
/// # Returns
/// `(sample, new_phase)` — thread `new_phase` into the next call.
///
/// # Edge cases
/// * `freq` and `ratio` as in [`sync_saw_step`]; with a `ratio` of 1 it is [`pulse_step`](crate::pulse_step)
/// * `width` is clamped to [0.001, 0.999]; 0.5 is a square wave
/// * The mean is not 0, and it moves with `ratio` and `width`
///
/// # Example
/// ```rust
/// let (y, next) = prime_osc::sync_pulse_step(0.49, 480.0, 2.5, 48_000.0, 0.5);
/// assert!((next - 0.5).abs() < 1e-6);
/// assert_eq!(y, 1.0);
/// ```
#[must_use]
pub fn sync_pulse_step(
    phase: f32,
    freq: f32,
    ratio: f32,
    sample_rate: f32,
    width: f32,
) -> (f32, f32) {
    let synced = Synced::advance(phase, freq, ratio, sample_rate);
    let width = width.clamp(0.001, 0.999);
    let plain = if synced.along.fract() < width {
        1.0
    } else {
        -1.0
    };
    let last = synced.last();
    // Where the last turn ends before it falls, it is still up and there is no jump at the start.
    let (last_fall, start) = if synced.end() > width {
        (last, synced.rounding_at_start())
    } else {
        (last - 1.0, 0.0)
    };
    let rises = synced.rounding(0.0, 1.0, last);
    let falls = synced.rounding(width, 0.0, last_fall);
    (plain + rises - falls + start, synced.next)
}
