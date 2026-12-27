//! Values worked out by hand, and rules that hold for every tempo and position.

#![expect(clippy::float_cmp, reason = "the values are exact")]

use prime_tempo::{
    bar_and_beat, beats_at, beats_to_nearest_tick, beats_to_samples, beats_to_seconds,
    beats_to_ticks, samples_per_beat, samples_to_beats, seconds_to_beats, ticks_to_beats,
    ticks_to_bpm,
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

/// When the ticks of a steady clock come.
fn steady(bpm: f64, per_beat: f64, count: u16) -> Vec<f64> {
    (0..count)
        .map(|tick| 1_000.0 + beats_to_seconds(ticks_to_beats(tick.into(), per_beat), bpm))
        .collect()
}

#[test]
fn too_few_ticks_or_ones_that_do_not_go_forward_have_no_tempo() {
    for times in [
        &[][..],
        &[1.0],
        &[1.0, 1.0],
        &[2.0, 1.0],
        &[1.0, f64::NAN],
        &[1.0, f64::INFINITY],
        &[f64::NAN, 1.0],
    ] {
        assert_eq!(ticks_to_bpm(times, 24.0), None, "{times:?}");
    }
    for per_beat in [0.0, -24.0, f64::NAN] {
        assert_eq!(ticks_to_bpm(&[1.0, 2.0], per_beat), None, "{per_beat}");
    }
}

#[test]
fn the_ticks_in_the_middle_count_less_than_those_at_the_ends() {
    // Weights of -1.5, -0.5, 0.5 and 1.5: the last tick is 0.1 s late, and then the third is.
    let bpm = |times: [f64; 4]| ticks_to_bpm(&times, 1.0).map_or(f64::NAN, |bpm| 60.0 / bpm);
    assert!(close(bpm([0.0, 1.0, 2.0, 3.1]), 1.03));
    assert!(close(bpm([0.0, 1.0, 2.1, 3.0]), 1.01));
}

#[test]
fn a_clock_that_counts_from_long_ago_loses_nothing() {
    // At 1e14 s two numbers are 1/64 s apart, so these times are exact.
    let times = (0..49_i32)
        .map(|tick| 1e14 + f64::from(tick) / 64.0)
        .collect::<Vec<_>>();
    assert_eq!(ticks_to_bpm(&times, 64.0), Some(60.0));
}

#[test]
fn a_new_tempo_is_there_once_all_ticks_came_after_it() {
    let slow = steady(100.0, 24.0, 49);
    let change = slow.last().copied().unwrap_or(f64::NAN);
    let fast = (1..49).map(|tick| change + f64::from(tick) * 60.0 / (24.0 * 140.0));
    let all = slow.into_iter().chain(fast).collect::<Vec<_>>();
    let found = all
        .windows(49)
        .map(|times| ticks_to_bpm(times, 24.0).unwrap_or(f64::NAN))
        .collect::<Vec<_>>();
    assert!((found[0] - 100.0).abs() < 1e-6 && (found[48] - 140.0).abs() < 1e-6);
    assert!(
        found.windows(2).all(|two| two[0] < two[1] + 1e-6),
        "{found:?}"
    );
}

proptest! {
    #[test]
    fn a_steady_clock_has_its_own_tempo(bpm in numbers(20.0..400.0), per_beat in 1_u8..=96, count in 2_u16..200) {
        let found = ticks_to_bpm(&steady(bpm, per_beat.into(), count), per_beat.into());
        // The times are rounded to about 1e-13 s, and two ticks can be as close as 1.5 ms.
        prop_assert!(found.is_some_and(|found| (found / bpm - 1.0).abs() < 1e-9), "{:?}", found);
    }

    #[test]
    fn the_tempo_of_uneven_ticks_lies_between_the_slowest_and_the_fastest_step(steps in proptest::collection::vec(numbers(0.001..1.0), 1..100)) {
        let times = std::iter::once(0.0)
            .chain(steps.iter().scan(0.0, |time, step| {
                *time += step;
                Some(*time)
            }))
            .collect::<Vec<_>>();
        let seconds = ticks_to_bpm(&times, 1.0).map_or(f64::NAN, |bpm| 60.0 / bpm);
        let shortest = steps.iter().copied().fold(f64::MAX, f64::min);
        let longest = steps.iter().copied().fold(0.0, f64::max);
        prop_assert!((shortest - 1e-9..=longest + 1e-9).contains(&seconds), "{} {} {}", shortest, seconds, longest);
    }

    #[test]
    fn two_beats_of_a_midi_clock_that_is_2_ms_off_are_within_1_bpm(late in proptest::collection::vec(numbers(-0.002..0.002), 49)) {
        let times = steady(120.0, 24.0, 49).iter().zip(&late).map(|(time, late)| time + late).collect::<Vec<_>>();
        let found = ticks_to_bpm(&times, 24.0);
        prop_assert!(found.is_some_and(|found| (found - 120.0).abs() < 1.0), "{:?}", found);
    }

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
