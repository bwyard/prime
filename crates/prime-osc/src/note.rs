//! Notes as numbers, as in MIDI, and their frequencies.

/// Number of the A that everything is tuned to.
const A4: f32 = 69.0;
const A4_HZ: f32 = 440.0;

/// Frequency of a note number, tuned to A4 = 440 Hz in equal steps.
///
/// # Math
///   f = 440 × 2^((note − 69) / 12)
///
/// Numbers between two notes are fine: 0.01 is one cent.
///
/// # Example
/// ```rust
/// assert_eq!(prime_osc::note_to_freq(69.0), 440.0);
/// assert!((prime_osc::note_to_freq(60.0) - 261.6256).abs() < 1e-3);
/// ```
#[must_use]
pub fn note_to_freq(note: f32) -> f32 {
    A4_HZ * ((note - A4) / 12.0).exp2()
}

/// Note number of a frequency, the way back from [`note_to_freq`].
///
/// # Math
///   note = 69 + 12 × log2(f / 440)
///
/// # Edge cases
/// * `freq <= 0` → the note of the smallest positive number, about -1549
///
/// # Example
/// ```rust
/// assert_eq!(prime_osc::freq_to_note(880.0), 81.0);
/// ```
#[must_use]
pub fn freq_to_note(freq: f32) -> f32 {
    A4 + 12.0 * (freq.max(f32::MIN_POSITIVE) / A4_HZ).log2()
}
