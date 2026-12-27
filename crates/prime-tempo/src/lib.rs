//! prime-tempo — Musical time: beats, seconds, samples, ticks, bars and rhythm.
//!
//! # Modules
//! - Seconds: [`beats_to_seconds`], [`seconds_to_beats`]
//! - Samples: [`samples_per_beat`], [`beats_to_samples`], [`samples_to_beats`]
//! - Ticks: [`beats_to_ticks`], [`beats_to_nearest_tick`], [`ticks_to_beats`], [`ticks_to_bpm`]
//! - Bars: [`bar_and_beat`], [`beats_at`]
//! - Steps: [`euclidean_hit`], [`rotate_step`], [`ratchet`], [`ratchet_position`], [`swing`], [`unswing`]
//! - Loops: [`loop_position`]
//!
//! # Convention
//! - A beat is what the tempo counts: at 120 BPM a beat lasts half a second.
//! - Beats, bars, samples, ticks and steps count from 0. All of them can be below 0, for a count-in.
//! - Nothing is rounded unless the name says so, because only the caller knows which side to round to.
//! - Everything is `f64`: an `f32` cannot count the samples of a song that lasts longer than six minutes.
//! - A tempo, sample rate, bar length or tick count of 0 or less has no meaning, and gives a result without meaning.
//!   The functions for steps and loops say what they give then: `NaN`, or `false`.
//!
//! Nothing here allocates, so all of it can run on an audio thread.

#![forbid(unsafe_code)]

mod rhythm;

pub use rhythm::{
    euclidean_hit, loop_position, ratchet, ratchet_position, rotate_step, swing, unswing,
};

const SECONDS_PER_MINUTE: f64 = 60.0;

// ── Seconds ───────────────────────────────────────────────────────────────

/// How long a number of beats lasts, in seconds.
///
/// # Math
///   seconds = beats × 60 / bpm
///
/// # Arguments
/// * `beats` - Number of beats, also below 0
/// * `bpm` - Tempo in beats per minute, above 0
///
/// # Example
/// ```rust
/// use prime_tempo::beats_to_seconds;
/// assert_eq!(beats_to_seconds(4.0, 120.0), 2.0);
/// ```
#[must_use]
pub fn beats_to_seconds(beats: f64, bpm: f64) -> f64 {
    beats * SECONDS_PER_MINUTE / bpm
}

/// How many beats fit in a number of seconds.
///
/// # Math
///   beats = seconds × bpm / 60
///
/// # Arguments
/// * `seconds` - Time in seconds, also below 0
/// * `bpm` - Tempo in beats per minute, above 0
///
/// # Example
/// ```rust
/// use prime_tempo::seconds_to_beats;
/// assert_eq!(seconds_to_beats(2.0, 120.0), 4.0);
/// ```
#[must_use]
pub fn seconds_to_beats(seconds: f64, bpm: f64) -> f64 {
    seconds * bpm / SECONDS_PER_MINUTE
}

// ── Samples ───────────────────────────────────────────────────────────────

/// How many samples one beat lasts. Not rounded, so beats that are added up stay in time.
///
/// # Math
///   samples per beat = sample_rate × 60 / bpm
///
/// # Arguments
/// * `bpm` - Tempo in beats per minute, above 0
/// * `sample_rate` - Samples per second, above 0
///
/// # Example
/// ```rust
/// use prime_tempo::samples_per_beat;
/// assert_eq!(samples_per_beat(120.0, 48_000.0), 24_000.0);
/// ```
#[must_use]
pub fn samples_per_beat(bpm: f64, sample_rate: f64) -> f64 {
    sample_rate * SECONDS_PER_MINUTE / bpm
}

/// The sample at which a beat falls. Not rounded.
///
/// # Math
///   samples = beats × sample_rate × 60 / bpm
///
/// # Arguments
/// * `beats` - Number of beats, also below 0
/// * `bpm` - Tempo in beats per minute, above 0
/// * `sample_rate` - Samples per second, above 0
///
/// # Example
/// ```rust
/// use prime_tempo::beats_to_samples;
/// assert_eq!(beats_to_samples(1.5, 120.0, 48_000.0), 36_000.0);
/// ```
#[must_use]
pub fn beats_to_samples(beats: f64, bpm: f64, sample_rate: f64) -> f64 {
    beats * samples_per_beat(bpm, sample_rate)
}

/// How many beats a number of samples lasts. While a tempo changes, add these up block by block.
///
/// # Math
///   beats = samples × bpm / (sample_rate × 60)
///
/// # Arguments
/// * `samples` - Number of samples, also below 0
/// * `bpm` - Tempo in beats per minute, above 0
/// * `sample_rate` - Samples per second, above 0
///
/// # Example
/// ```rust
/// use prime_tempo::samples_to_beats;
/// assert_eq!(samples_to_beats(36_000.0, 120.0, 48_000.0), 1.5);
///
/// // Two blocks, the second one twice as fast.
/// let position = samples_to_beats(24_000.0, 60.0, 48_000.0) + samples_to_beats(24_000.0, 120.0, 48_000.0);
/// assert_eq!(position, 1.5);
/// ```
#[must_use]
pub fn samples_to_beats(samples: f64, bpm: f64, sample_rate: f64) -> f64 {
    samples * bpm / (sample_rate * SECONDS_PER_MINUTE)
}

// ── Ticks ─────────────────────────────────────────────────────────────────

/// Beats in ticks. Not rounded: round up for the first tick at or after a moment.
///
/// # Math
///   ticks = beats × ticks_per_beat
///
/// # Arguments
/// * `beats` - Number of beats, also below 0
/// * `ticks_per_beat` - Ticks in one beat, for example 24 for a MIDI clock
///
/// # Example
/// ```rust
/// use prime_tempo::beats_to_ticks;
/// assert_eq!(beats_to_ticks(0.26, 100.0).ceil(), 26.0);
/// assert_eq!(beats_to_ticks(-0.5, 960.0), -480.0);
/// ```
#[must_use]
pub fn beats_to_ticks(beats: f64, ticks_per_beat: f64) -> f64 {
    beats * ticks_per_beat
}

/// The tick closest to a beat. Exactly between two ticks it is the later one, also below 0.
///
/// # Math
///   tick = ⌊beats × ticks_per_beat + ½⌋
///
/// # Arguments
/// * `beats` - Number of beats, also below 0
/// * `ticks_per_beat` - Ticks in one beat
///
/// # Example
/// ```rust
/// use prime_tempo::beats_to_nearest_tick;
/// assert_eq!(beats_to_nearest_tick(1.0 / 3.0, 100.0), 33.0);
/// assert_eq!(beats_to_nearest_tick(0.5, 1.0), 1.0);
/// assert_eq!(beats_to_nearest_tick(-0.5, 1.0), 0.0);
/// ```
#[must_use]
pub fn beats_to_nearest_tick(beats: f64, ticks_per_beat: f64) -> f64 {
    let ticks = beats_to_ticks(beats, ticks_per_beat);
    let below = ticks.floor();
    // `(ticks + 0.5).floor()` is one too high just below a half, where the sum itself is rounded.
    if ticks - below < 0.5 {
        below
    } else {
        below + 1.0
    }
}

/// Ticks in beats.
///
/// # Math
///   beats = ticks / ticks_per_beat
///
/// # Arguments
/// * `ticks` - Number of ticks, also below 0
/// * `ticks_per_beat` - Ticks in one beat, above 0
///
/// # Example
/// ```rust
/// use prime_tempo::ticks_to_beats;
/// assert_eq!(ticks_to_beats(1_440.0, 960.0), 1.5);
/// ```
#[must_use]
pub fn ticks_to_beats(ticks: f64, ticks_per_beat: f64) -> f64 {
    ticks / ticks_per_beat
}

/// The tempo of ticks that came at these times. One that is late or early hardly changes it.
///
/// It is the slope of the straight line that fits all the times best (least squares). So it always lies between the
/// tempos of the slowest and the fastest step from one tick to the next. More ticks make it steadier, and slower to
/// follow a new tempo: it is there when all of them came after the change.
///
/// # Math
///   wᵢ = i − (n − 1) / 2, seconds per tick = Σ wᵢ tᵢ / Σ wᵢ², bpm = 60 / (ticks_per_beat × seconds per tick)
///
/// # Arguments
/// * `times` - When each tick came, in seconds, the oldest first. None may be missing
/// * `ticks_per_beat` - Ticks in one beat, for example 24 for a MIDI clock
///
/// # Returns
/// The tempo in beats per minute, or `None` for fewer than two ticks, for times that do not go forward, and for a
/// number that is not one
///
/// # Example
/// ```rust
/// use prime_tempo::ticks_to_bpm;
/// assert_eq!(ticks_to_bpm(&[1.0, 1.5, 2.0], 1.0), Some(120.0));
/// assert_eq!(ticks_to_bpm(&[1.0], 1.0), None);
/// ```
#[must_use]
pub fn ticks_to_bpm(times: &[f64], ticks_per_beat: f64) -> Option<f64> {
    let first = times.first()?;
    let middle = (times.len() - 1) as f64 / 2.0;
    let (rise, run) = times
        .iter()
        .enumerate()
        .map(|(tick, time)| (tick as f64 - middle, time - first))
        .fold((0.0, 0.0), |(rise, run), (from_middle, time)| {
            (rise + from_middle * time, run + from_middle * from_middle)
        });
    let bpm = SECONDS_PER_MINUTE * run / (ticks_per_beat * rise);
    (bpm.is_finite() && bpm > 0.0).then_some(bpm)
}

// ── Bars ──────────────────────────────────────────────────────────────────

/// The bar a beat falls in, and the beat inside that bar. Both count from 0.
///
/// Before beat 0 the bars are −1, −2 and so on, and the beat inside a bar still counts up from its bar line.
///
/// # Math
///   bar = ⌊beats / beats_per_bar⌋, beat = beats − bar × beats_per_bar
///
/// # Arguments
/// * `beats` - Beats since the start, also below 0
/// * `beats_per_bar` - Length of a bar in beats, above 0
///
/// # Returns
/// `(bar, beat)`, where `bar` is a whole number and `0 ≤ beat < beats_per_bar`
///
/// # Example
/// ```rust
/// use prime_tempo::bar_and_beat;
/// assert_eq!(bar_and_beat(9.5, 4.0), (2.0, 1.5));
/// assert_eq!(bar_and_beat(-1.0, 4.0), (-1.0, 3.0));
/// ```
#[must_use]
pub fn bar_and_beat(beats: f64, beats_per_bar: f64) -> (f64, f64) {
    let beat = beats.rem_euclid(beats_per_bar);
    // A tiny step before a bar line is rounded onto it, and then belongs to the next bar.
    let beat = if beat < beats_per_bar { beat } else { 0.0 };
    // Adding 0 turns −0 into 0.
    (((beats - beat) / beats_per_bar).round() + 0.0, beat + 0.0)
}

/// Beats since the start for a beat inside a bar: the way back from [`bar_and_beat`].
///
/// # Math
///   beats = bar × beats_per_bar + beat
///
/// # Arguments
/// * `bar` - Bar, counted from 0, also below 0
/// * `beat` - Beat inside the bar, counted from 0
/// * `beats_per_bar` - Length of a bar in beats
///
/// # Example
/// ```rust
/// use prime_tempo::beats_at;
/// assert_eq!(beats_at(2.0, 1.5, 4.0), 9.5);
/// assert_eq!(beats_at(-1.0, 3.0, 4.0), -1.0);
/// ```
#[must_use]
pub fn beats_at(bar: f64, beat: f64, beats_per_bar: f64) -> f64 {
    bar * beats_per_bar + beat
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
