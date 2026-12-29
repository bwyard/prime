//! Note numbers against the frequencies in every tuning table.

use prime_osc::{freq_to_note, note_to_freq, semitones_to_ratio};
use proptest::prelude::*;
use random_numbers::numbers;

#[test]
fn the_notes_have_their_known_frequencies() {
    for (note, hz) in [
        (0.0, 8.175_799),
        (21.0, 27.5),
        (60.0, 261.625_55),
        (69.0, 440.0),
        (108.0, 4_186.009),
        (127.0, 12_543.854),
    ] {
        assert!((note_to_freq(note) / hz - 1.0).abs() < 1e-6, "{note}");
        assert!((freq_to_note(hz) - note).abs() < 1e-4, "{hz}");
    }
}

#[test]
fn the_intervals_have_their_known_ratios() {
    for (semitones, ratio) in [
        (-24.0, 0.25),
        (-1.0, 0.943_874_3),
        (0.0, 1.0),
        (0.01, 1.000_577_8),
        (4.0, 1.259_921),
        (7.0, 1.498_307),
        (12.0, 2.0),
        (120.0, 1_024.0),
    ] {
        assert!(
            (semitones_to_ratio(semitones) / ratio - 1.0).abs() < 1e-6,
            "{semitones}"
        );
    }
}

#[test]
fn no_frequency_still_gives_a_number() {
    for freq in [0.0, -440.0, f32::MIN_POSITIVE] {
        assert!((freq_to_note(freq) + 1_549.0).abs() < 1.0, "{freq}");
    }
}

proptest! {
    #[test]
    fn intervals_add_up_and_their_ratios_multiply(a in numbers(-48.0_f32..48.0), b in numbers(-48.0_f32..48.0)) {
        let both = semitones_to_ratio(a) * semitones_to_ratio(b);
        prop_assert!((semitones_to_ratio(a + b) / both - 1.0).abs() < 1e-5);
        prop_assert!((note_to_freq(60.0 + a) / note_to_freq(60.0) / semitones_to_ratio(a) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn there_and_back_is_the_same_note(note in numbers(-24.0_f32..140.0)) {
        prop_assert!((freq_to_note(note_to_freq(note)) - note).abs() < 1e-3);
        prop_assert!((note_to_freq(note + 12.0) / note_to_freq(note) - 2.0).abs() < 1e-5);
    }
}
