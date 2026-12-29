//! Decibels against the gains in every table.

use prime_signal::db_to_gain;
use proptest::prelude::*;
use random_numbers::numbers;

#[test]
fn the_decibels_have_their_known_gains() {
    for (db, gain) in [
        (-60.0, 0.001),
        (-20.0, 0.1),
        (-6.0, 0.501_187_2),
        (0.0, 1.0),
        (6.0, 1.995_262_3),
        (40.0, 100.0),
    ] {
        assert!((db_to_gain(db) / gain - 1.0).abs() < 1e-5, "{db}");
    }
}

#[test]
fn endlessly_far_down_is_silence() {
    assert!(db_to_gain(f32::NEG_INFINITY).abs() < f32::MIN_POSITIVE);
}

proptest! {
    #[test]
    fn decibels_add_up_and_their_gains_multiply(a in numbers(-60.0_f32..40.0), b in numbers(-60.0_f32..40.0)) {
        let both = db_to_gain(a) * db_to_gain(b);
        prop_assert!((db_to_gain(a + b) / both - 1.0).abs() < 1e-5);
    }
}
