//! What `prime-tempo` has, for JavaScript.

use wasm_bindgen::prelude::*;

/// How long a number of beats lasts, in seconds.
///
/// ```
/// assert_eq!(prime_wasm::beats_to_seconds(4.0, 120.0), 2.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn beats_to_seconds(beats: f64, bpm: f64) -> f64 {
    prime_tempo::beats_to_seconds(beats, bpm)
}

/// How many beats fit in a number of seconds.
///
/// ```
/// assert_eq!(prime_wasm::seconds_to_beats(2.0, 120.0), 4.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn seconds_to_beats(seconds: f64, bpm: f64) -> f64 {
    prime_tempo::seconds_to_beats(seconds, bpm)
}

/// How many samples one beat lasts. Not rounded.
///
/// ```
/// assert_eq!(prime_wasm::samples_per_beat(120.0, 48_000.0), 24_000.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn samples_per_beat(bpm: f64, sample_rate: f64) -> f64 {
    prime_tempo::samples_per_beat(bpm, sample_rate)
}

/// The sample at which a beat falls. Not rounded.
///
/// ```
/// assert_eq!(prime_wasm::beats_to_samples(1.5, 120.0, 48_000.0), 36_000.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn beats_to_samples(beats: f64, bpm: f64, sample_rate: f64) -> f64 {
    prime_tempo::beats_to_samples(beats, bpm, sample_rate)
}

/// How many beats a number of samples lasts.
///
/// ```
/// assert_eq!(prime_wasm::samples_to_beats(36_000.0, 120.0, 48_000.0), 1.5);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn samples_to_beats(samples: f64, bpm: f64, sample_rate: f64) -> f64 {
    prime_tempo::samples_to_beats(samples, bpm, sample_rate)
}

/// Beats in ticks. Not rounded.
///
/// ```
/// assert_eq!(prime_wasm::beats_to_ticks(-0.5, 960.0), -480.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn beats_to_ticks(beats: f64, ticks_per_beat: f64) -> f64 {
    prime_tempo::beats_to_ticks(beats, ticks_per_beat)
}

/// The tick closest to a beat. Exactly between two ticks it is the later one, also below 0.
///
/// ```
/// assert_eq!(prime_wasm::beats_to_nearest_tick(-0.5, 1.0), 0.0);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn beats_to_nearest_tick(beats: f64, ticks_per_beat: f64) -> f64 {
    prime_tempo::beats_to_nearest_tick(beats, ticks_per_beat)
}

/// Ticks in beats.
///
/// ```
/// assert_eq!(prime_wasm::ticks_to_beats(1_440.0, 960.0), 1.5);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn ticks_to_beats(ticks: f64, ticks_per_beat: f64) -> f64 {
    prime_tempo::ticks_to_beats(ticks, ticks_per_beat)
}

/// The bar a beat falls in, and the beat inside that bar. Returns `[bar, beat]`, both counted from 0.
///
/// ```
/// assert_eq!(*prime_wasm::bar_and_beat(-1.0, 4.0), [-1.0, 3.0]);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn bar_and_beat(beats: f64, beats_per_bar: f64) -> Box<[f64]> {
    let (bar, beat) = prime_tempo::bar_and_beat(beats, beats_per_bar);
    vec![bar, beat].into_boxed_slice()
}

/// Beats since the start for a beat inside a bar: the way back from `bar_and_beat`.
///
/// ```
/// assert_eq!(prime_wasm::beats_at(2.0, 1.5, 4.0), 9.5);
/// ```
#[wasm_bindgen]
#[must_use]
pub fn beats_at(bar: f64, beat: f64, beats_per_bar: f64) -> f64 {
    prime_tempo::beats_at(bar, beat, beats_per_bar)
}
