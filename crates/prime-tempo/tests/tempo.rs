//! Values worked out by hand, and rules that hold for every tempo and position.

#![expect(clippy::float_cmp, reason = "the values are exact")]

use prime_tempo::{
    bar_and_beat, beats_at, beats_to_nearest_tick, beats_to_samples, beats_to_seconds,
    beats_to_ticks, samples_per_beat, samples_to_beats, seconds_to_beats, ticks_to_beats,
};
use proptest::prelude::*;
use random_numbers::numbers;

/// About a day of music at a normal tempo, on both sides of the start.
const FAR: f64 = 200_000.0;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1.0)
}

#[test]
fn a_beat_lasts_as_long_as_the_tempo_says() {
    let seconds = [60.0, 90.0, 120.0, 174.0].map(|bpm| beats_to_seconds(1.0, bpm));
    assert_eq!(seconds, [1.0, 60.0 / 90.0, 0.5, 60.0 / 174.0]);
}

#[test]
fn a_beat_that_is_no_whole_number_of_samples_stays_exact() {
    // 44,100 × 60 / 174 is 15,206.896…; rounded per beat, an hour would drift by about 24 ms.
    let hour = 174.0 * 60.0;
    assert!(close(samples_per_beat(174.0, 44_100.0), 441_000.0 / 29.0));
    assert!(close(
        beats_to_samples(hour, 174.0, 44_100.0),
        44_100.0 * 3_600.0
    ));
}

#[test]
fn a_count_in_lies_before_the_first_bar() {
    let places = [-4.0, -3.0, -0.5, 0.0, 3.5, 4.0].map(|beats| bar_and_beat(beats, 4.0));
    assert_eq!(
        places,
        [
            (-1.0, 0.0),
            (-1.0, 1.0),
            (-1.0, 3.5),
            (0.0, 0.0),
            (0.0, 3.5),
            (1.0, 0.0)
        ]
    );
}

#[test]
fn a_bar_can_have_any_length() {
    assert_eq!(bar_and_beat(7.0, 3.0), (2.0, 1.0));
    assert_eq!(bar_and_beat(8.0, 3.5), (2.0, 1.0));
}

#[test]
fn a_moment_too_close_to_the_bar_line_to_tell_apart_belongs_to_the_next_bar() {
    assert_eq!(bar_and_beat(-1e-20, 4.0), (0.0, 0.0));
}

#[test]
fn a_bar_line_is_at_plain_zero() {
    // −0 equals 0, but is shown as "-0".
    let places = [-4.0, -0.0, -1e-20].map(|beats| bar_and_beat(beats, 4.0));
    assert!(
        places.iter().all(|(bar, beat)| {
            (*bar != 0.0 || bar.is_sign_positive()) && beat.is_sign_positive()
        })
    );
}

#[test]
fn halfway_between_two_ticks_is_the_later_one() {
    let ticks = [-1.5, -0.5, 0.5, 2.5].map(|beats| beats_to_nearest_tick(beats, 1.0));
    assert_eq!(ticks, [-1.0, 0.0, 1.0, 3.0]);
}

#[test]
fn a_tick_just_below_a_half_goes_down() {
    let below = 0.5_f64.next_down();
    assert_eq!(beats_to_nearest_tick(below, 1.0), 0.0);
}

#[test]
fn blocks_find_every_tick_of_a_song_once() {
    // Two beats of count-in and the first bar at 120 BPM, in blocks that no tick lines up with.
    let first_tick = |block: i32| {
        let start = f64::from(block * 511 - 48_000);
        beats_to_ticks(samples_to_beats(start, 120.0, 48_000.0), 24.0).ceil()
    };
    let ticks = (0..283)
        .flat_map(|block| {
            std::iter::successors(Some(first_tick(block)), |tick| Some(tick + 1.0))
                .take_while(move |tick| *tick < first_tick(block + 1))
        })
        .collect::<Vec<_>>();
    let expected = (-48_i32..97).map(f64::from).collect::<Vec<_>>();
    assert_eq!(ticks, expected);
}

proptest! {
    #[test]
    fn seconds_and_back_give_the_same_beats(beats in numbers(-FAR..FAR), bpm in numbers(1.0..1_000.0)) {
        prop_assert!(close(seconds_to_beats(beats_to_seconds(beats, bpm), bpm), beats));
    }

    #[test]
    fn samples_and_back_give_the_same_beats(beats in numbers(-FAR..FAR), bpm in numbers(1.0..1_000.0), rate in numbers(8_000.0..192_000.0)) {
        prop_assert!(close(samples_to_beats(beats_to_samples(beats, bpm, rate), bpm, rate), beats));
    }

    #[test]
    fn samples_and_seconds_agree(beats in numbers(-FAR..FAR), bpm in numbers(1.0..1_000.0), rate in numbers(8_000.0..192_000.0)) {
        prop_assert!(close(beats_to_samples(beats, bpm, rate), beats_to_seconds(beats, bpm) * rate));
    }

    #[test]
    fn a_whole_tick_survives_the_way_there_and_back(tick in -200_000_000_i32..200_000_000, per_beat in 1_u16..=9_600) {
        let (tick, per_beat) = (f64::from(tick), f64::from(per_beat));
        prop_assert_eq!(beats_to_nearest_tick(ticks_to_beats(tick, per_beat), per_beat), tick);
    }

    #[test]
    fn the_nearest_tick_is_at_most_half_a_tick_away(beats in numbers(-FAR..FAR), per_beat in numbers(1.0..9_600.0)) {
        let tick = beats_to_nearest_tick(beats, per_beat);
        prop_assert_eq!(tick, tick.floor());
        prop_assert!((tick - beats_to_ticks(beats, per_beat)).abs() <= 0.5);
    }

    #[test]
    fn a_place_in_a_bar_leads_back_to_the_beat(beats in numbers(-FAR..FAR), per_bar in numbers(0.25..64.0)) {
        let (bar, beat) = bar_and_beat(beats, per_bar);
        prop_assert_eq!(bar, bar.floor());
        prop_assert!((0.0..per_bar).contains(&beat));
        prop_assert!(close(beats_at(bar, beat, per_bar), beats));
    }

    #[test]
    fn every_beat_of_a_bar_keeps_its_place(bar in -10_000_i32..10_000, beat in 0_u8..16, per_bar in 1_u8..=16) {
        prop_assume!(beat < per_bar);
        let (bar, beat, per_bar) = (f64::from(bar), f64::from(beat), f64::from(per_bar));
        prop_assert_eq!(bar_and_beat(beats_at(bar, beat, per_bar), per_bar), (bar, beat));
    }
}
