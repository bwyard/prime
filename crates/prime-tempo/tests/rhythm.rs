//! Published patterns, values worked out by hand, and rules that hold for every loop and position.

#![expect(clippy::float_cmp, reason = "the values are exact")]

use prime_tempo::{
    bar_and_beat, euclidean_hit, loop_position, ratchet, ratchet_position, rotate_step, swing,
    unswing,
};
use proptest::prelude::*;
use random_numbers::numbers;

/// Days of steps, on both sides of the start.
const FAR: f64 = 1_000_000.0;
/// From here on every number is whole.
const ALL_WHOLE: f64 = 4_503_599_627_370_496.0;
const NOT_FINITE: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

fn hits_in(steps: i32, hits: i32, rotation: i32) -> Vec<i32> {
    (0..steps)
        .filter(|&step| euclidean_hit(step.into(), hits.into(), steps.into(), rotation.into()))
        .collect()
}

/// From each hit to the next one, and from the last to the first of the next round.
fn gaps(places: &[i32], steps: i32) -> Vec<i32> {
    let next = places
        .iter()
        .skip(1)
        .copied()
        .chain(places.first().map(|first| first + steps));
    places.iter().zip(next).map(|(a, b)| b - a).collect()
}

/// The list in Toussaint's paper of 2005, as the gaps between hits.
const PUBLISHED: [(i32, i32, &[i32]); 23] = [
    (1, 2, &[2]),
    (1, 3, &[3]),
    (1, 4, &[4]),
    (2, 3, &[2, 1]),
    (2, 5, &[2, 3]),
    (3, 4, &[2, 1, 1]),
    (3, 5, &[2, 2, 1]),
    (3, 7, &[2, 2, 3]),
    (3, 8, &[3, 3, 2]),
    (4, 7, &[2, 2, 2, 1]),
    (4, 9, &[2, 2, 2, 3]),
    (4, 11, &[3, 3, 3, 2]),
    (5, 6, &[2, 1, 1, 1, 1]),
    (5, 7, &[2, 1, 2, 1, 1]),
    (5, 8, &[2, 1, 2, 1, 2]),
    (5, 9, &[2, 2, 2, 2, 1]),
    (5, 11, &[2, 2, 2, 2, 3]),
    (5, 12, &[3, 2, 3, 2, 2]),
    (5, 16, &[3, 3, 3, 3, 4]),
    (7, 8, &[2, 1, 1, 1, 1, 1, 1]),
    (7, 12, &[2, 1, 2, 2, 1, 2, 2]),
    (7, 16, &[3, 2, 2, 3, 2, 2, 2]),
    (9, 16, &[2, 1, 2, 2, 2, 1, 2, 2, 2]),
];

#[test]
fn the_published_patterns_come_out_up_to_rotation() {
    let long: [(i32, i32, &[i32]); 3] = [
        (4, 12, &[3, 3, 3, 3]),
        (11, 24, &[3, 2, 2, 2, 2, 3, 2, 2, 2, 2, 2]),
        (13, 24, &[2, 1, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2]),
    ];
    let wrong = PUBLISHED
        .iter()
        .chain(&long)
        .filter(|(hits, steps, published)| {
            let found = gaps(&hits_in(*steps, *hits, 0), *steps);
            published.iter().sum::<i32>() != *steps
                || !(0..found.len())
                    .any(|n| [&found[n..], &found[..n]].concat().as_slice() == *published)
        })
        .collect::<Vec<_>>();
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn a_loop_without_steps_has_no_hits() {
    for steps in [0.0, 0.99, -0.0, -8.0, f64::NAN, f64::INFINITY] {
        assert!(!euclidean_hit(0.0, 3.0, steps, 0.0), "{steps}");
        assert!(!euclidean_hit(0.0, 1e300, steps, 0.0), "{steps}");
        assert!(rotate_step(0.0, steps, 0.0).is_nan(), "{steps}");
    }
}

#[test]
fn a_loop_can_have_one_step() {
    assert!(euclidean_hit(-3.0, 1.0, 1.0, 5.0));
    assert!(!euclidean_hit(-3.0, 0.0, 1.0, 5.0));
    assert_eq!(rotate_step(-3.0, 1.0, 5.0), 0.0);
}

#[test]
fn too_many_hits_fill_the_loop_and_too_few_leave_it_empty() {
    let found =
        |hits: f64| (-8..8_i32).filter(move |&step| euclidean_hit(step.into(), hits, 8.0, 0.0));
    for hits in [8.0, 9.0, 1e300, f64::MAX, f64::INFINITY] {
        assert_eq!(found(hits).count(), 16, "{hits}");
    }
    for hits in [0.0, 0.99, -0.0, -3.0, -1e300, f64::NEG_INFINITY, f64::NAN] {
        assert_eq!(found(hits).count(), 0, "{hits}");
    }
}

#[test]
fn a_step_or_rotation_that_is_not_finite_has_no_place() {
    for number in NOT_FINITE {
        for hits in [3.0, 8.0] {
            assert!(!euclidean_hit(number, hits, 8.0, 0.0));
            assert!(!euclidean_hit(0.0, hits, 8.0, number));
        }
        assert!(rotate_step(number, 8.0, 0.0).is_nan());
        assert!(rotate_step(0.0, 8.0, number).is_nan());
    }
}

#[test]
fn a_part_behind_the_point_is_rounded_down() {
    assert_eq!(rotate_step(-0.5, 4.9, 1.9), 2.0);
    assert!(euclidean_hit(3.9, 3.9, 8.9, 0.9));
    assert!(!euclidean_hit(2.9, 3.9, 8.9, 0.9));
}

#[test]
fn a_huge_step_or_rotation_keeps_its_place() {
    // 2^80 is 1 more than a multiple of 3.
    let huge = 80.0_f64.exp2();
    assert_eq!(rotate_step(huge, 3.0, 0.0), 1.0);
    assert_eq!(rotate_step(0.0, 3.0, huge), 2.0);
    assert_eq!(rotate_step(huge, 3.0, -1.0), 2.0);
}

#[test]
fn a_step_that_is_rounded_onto_the_end_is_the_first_one() {
    assert_eq!(rotate_step(-1.0, 1e300, 0.0), 0.0);
    assert_eq!(
        rotate_step(-1.0, 2.0 * ALL_WHOLE, 0.0),
        2.0 * ALL_WHOLE - 1.0
    );
}

#[test]
fn the_first_step_is_at_plain_zero() {
    for step in [-8.0, -0.0, 0.0, 8.0] {
        assert!(rotate_step(step, 4.0, 0.0).is_sign_positive());
        assert!(loop_position(step, 0.0, 4.0).is_sign_positive());
        assert!(ratchet(step, 4.0).1.is_sign_positive());
    }
    assert!(loop_position(-1e-20, -0.0, 4.0).is_sign_positive());
}

#[test]
fn a_whole_step_is_one_repeat() {
    assert_eq!(ratchet(7.25, 1.0), (0.0, 0.25));
    assert_eq!(ratchet(-0.25, 1.9), (0.0, 0.75));
    assert_eq!(ratchet_position(7.0, 0.0, 1.9), 7.0);
}

#[test]
fn a_repeat_outside_the_step_is_in_the_next_one() {
    assert_eq!(ratchet_position(7.0, 5.0, 4.0), 8.25);
    assert_eq!(ratchet_position(7.0, -1.0, 4.0), 6.75);
}

#[test]
fn just_before_a_line_is_the_end_of_the_repeat_before_it() {
    let below_one = 1.0_f64.next_down();
    assert_eq!(ratchet(-1e-20, 4.0), (3.0, below_one));
    assert_eq!(ratchet(-1e-20, 1.0), (0.0, below_one));
    assert_eq!(ratchet(0.25_f64.next_down(), 4.0), (0.0, below_one));
}

#[test]
fn a_position_that_cannot_tell_repeats_apart_stays_in_its_step() {
    for repeats in [1.0, 2.0, 16.0] {
        for position in [2.0 * ALL_WHOLE, 1e300, -1e300] {
            let (repeat, place) = ratchet(position, repeats);
            assert!((0.0..repeats).contains(&repeat), "{position}: {repeat}");
            assert!((0.0..1.0).contains(&place), "{position}: {place}");
        }
    }
}

#[test]
fn a_step_without_repeats_has_no_place() {
    let is_nothing = |(repeat, place): (f64, f64)| repeat.is_nan() && place.is_nan();
    for repeats in [0.0, 0.99, -4.0, f64::NAN, f64::INFINITY] {
        assert!(is_nothing(ratchet(0.5, repeats)), "{repeats}");
        assert!(ratchet_position(0.0, 1.0, repeats).is_nan(), "{repeats}");
    }
    for position in NOT_FINITE {
        assert!(is_nothing(ratchet(position, 4.0)), "{position}");
    }
}

#[test]
fn swing_moves_the_odd_steps_only() {
    let steps = [-2.0, -1.0, 0.0, 1.0, 2.0, 3.0];
    assert_eq!(
        steps.map(|step| swing(step, 0.625)),
        [-2.0, -0.75, 0.0, 1.25, 2.0, 3.25]
    );
    assert_eq!(
        steps.map(|step| swing(step, 0.25)),
        [-2.0, -1.5, 0.0, 0.5, 2.0, 2.5]
    );
}

#[test]
fn what_lies_between_two_steps_moves_along() {
    assert_eq!([0.5, 1.5].map(|step| swing(step, 0.75)), [0.75, 1.75]);
    assert_eq!([-1.25, -0.25].map(|at| unswing(at, 0.75)), [-1.5, -0.5]);
}

#[test]
fn a_step_needs_a_length() {
    for share in [
        0.0,
        1.0,
        -0.5,
        1.5,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        for position in [0.0, 0.5, 1.5] {
            assert!(swing(position, share).is_nan(), "{share}");
            assert!(unswing(position, share).is_nan(), "{share}");
        }
    }
}

#[test]
fn swing_of_no_real_position_is_none() {
    for position in NOT_FINITE {
        for share in [0.3, 0.5, 0.7] {
            assert!(!swing(position, share).is_finite());
            assert!(!unswing(position, share).is_finite());
        }
        assert!(swing(position, 0.7).is_nan());
        assert!(unswing(position, 0.7).is_nan());
    }
}

#[test]
fn a_huge_position_swings_without_leaving_its_pair() {
    for position in [2.0 * ALL_WHOLE, 1e300, -1e300, f64::MAX] {
        assert_eq!(swing(position, 0.7), position);
        assert_eq!(unswing(position, 0.7), position);
    }
}

#[test]
fn a_loop_can_start_anywhere_and_have_any_length() {
    let looped = [-4.0, 1.25, 1.5, 3.75, 4.0, 6.25].map(|at| loop_position(at, 1.5, 2.5));
    assert_eq!(looped, [3.5, 3.75, 1.5, 3.75, 1.5, 3.75]);
    assert_eq!(loop_position(0.0, -5.0, 2.0), -4.0);
}

#[test]
fn a_moment_too_close_to_the_end_to_tell_apart_is_the_start() {
    assert_eq!(loop_position(-1e-20, 0.0, 4.0), 0.0);
    assert_eq!(loop_position(3.0 - 1e-20, 3.0, 4.0), 3.0);
    assert_eq!(loop_position(1.0_f64.next_down(), 1.0, 1e10), 1.0);
}

#[test]
fn a_position_far_away_keeps_its_place() {
    // 2^80 is 1 more than a multiple of 3, and this far away 1 is lost.
    let huge = 80.0_f64.exp2();
    assert_eq!(loop_position(huge, 1.0, 3.0), 1.0);
    assert_eq!(loop_position(huge, 2.0, 3.0), 4.0);
}

#[test]
fn a_loop_without_length_has_no_place() {
    for length in [0.0, -0.0, -4.0, f64::NAN, f64::INFINITY] {
        assert!(loop_position(1.0, 0.0, length).is_nan(), "{length}");
        assert!(loop_position(0.0, 0.0, length).is_nan(), "{length}");
    }
    for number in NOT_FINITE {
        assert!(loop_position(number, 0.0, 4.0).is_nan());
        assert!(loop_position(1.0, number, 4.0).is_nan());
    }
}

proptest! {
    #[test]
    fn every_loop_has_exactly_its_hits(steps in 1_i32..200, share in 0_i32..=100, rotation in -500_i32..500) {
        let hits = steps * share / 100;
        prop_assert_eq!(hits_in(steps, hits, rotation).len(), usize::try_from(hits).unwrap());
    }

    /// Up to rotation only one loop has this: Demaine and others, "The distance geometry of music" (2009).
    #[test]
    fn any_number_of_gaps_in_a_row_is_as_even_as_whole_steps_allow(steps in 1_i32..64, share in 1_i32..=100, rotation in -100_i32..100) {
        let hits = (steps * share / 100).max(1);
        let gaps = gaps(&hits_in(steps, hits, rotation), steps);
        let count = gaps.len();
        for row in 1..=count {
            let even = i32::try_from(row).unwrap() * steps;
            for first in 0..count {
                let length = gaps.iter().cycle().skip(first).take(row).sum::<i32>();
                prop_assert!(length == even / hits || length == (even + hits - 1) / hits);
            }
        }
    }

    #[test]
    fn hit_number_n_is_where_the_formula_says(steps in 1_i32..200, share in 1_i32..=100) {
        let hits = (steps * share / 100).max(1);
        let expected = (0..hits).map(|n| (n * steps + hits - 1) / hits).collect::<Vec<_>>();
        prop_assert_eq!(hits_in(steps, hits, 0), expected);
    }

    #[test]
    fn whole_loops_change_nothing(step in -100_000_i32..100_000, steps in 1_i32..64, hits in 0_i32..70, rotation in -100_i32..100, loops in -1_000_i32..1_000) {
        let hit = |step: i32, rotation: i32| euclidean_hit(step.into(), hits.into(), steps.into(), rotation.into());
        prop_assert_eq!(hit(step, rotation + loops * steps), hit(step, rotation));
        prop_assert_eq!(hit(step + loops * steps, rotation), hit(step, rotation));
        prop_assert_eq!(hit(step + rotation, rotation), hit(step, 0));
    }

    #[test]
    fn a_rotated_step_is_the_whole_number_it_should_be(step in any::<i32>(), steps in 1..=i32::MAX, rotation in any::<i32>()) {
        let expected = (i64::from(step) - i64::from(rotation)).rem_euclid(steps.into());
        prop_assert_eq!(rotate_step(step.into(), steps.into(), rotation.into()), expected as f64);
    }

    #[test]
    fn the_start_of_a_repeat_is_in_that_repeat(step in -1_000_000_i32..1_000_000, repeats in 1_i32..1_000, share in 0_i32..1_000) {
        let repeat = f64::from(repeats * share / 1_000);
        let (step, repeats) = (f64::from(step), f64::from(repeats));
        prop_assert_eq!(ratchet(ratchet_position(step, repeat, repeats), repeats), (repeat, 0.0));
    }

    #[test]
    fn just_before_a_repeat_is_the_one_before_it(step in -1_000_i32..1_000, repeats in 2_i32..100, share in 0_i32..1_000) {
        let repeat = 1.0 + f64::from((repeats - 1) * share / 1_000);
        for step in [0.0, f64::from(step)] {
            let start = ratchet_position(step, repeat, repeats.into());
            prop_assert_eq!(ratchet(start.next_down(), repeats.into()).0, repeat - 1.0);
        }
    }

    #[test]
    fn a_repeat_and_its_place_lead_back(position in numbers(-FAR..FAR), repeats in 1_i32..64) {
        let repeats = f64::from(repeats);
        let (repeat, place) = ratchet(position, repeats);
        prop_assert_eq!(repeat, repeat.floor());
        prop_assert!((0.0..repeats).contains(&repeat));
        prop_assert!((0.0..1.0).contains(&place));
        prop_assert!((ratchet_position(position.floor(), repeat + place, repeats) - position).abs() < 1e-9);
    }

    #[test]
    fn more_repeats_than_a_step_has_positions_stay_in_range(position in numbers(-4.0..4.0), digits in 0_u8..=250) {
        let repeats = 10.0_f64.powi(digits.into());
        for position in [position, -1e-20, 0.0] {
            let (repeat, place) = ratchet(position, repeats);
            prop_assert!((0.0..repeats).contains(&repeat));
            prop_assert!((0.0..1.0).contains(&place));
        }
    }

    #[test]
    fn swing_keeps_the_order(position in numbers(-FAR..FAR), later in numbers(0.0..3.0), share in numbers(0.001..0.999)) {
        prop_assert!(swing(position, share) <= swing(position + later, share));
        prop_assert!(unswing(position, share) <= unswing(position + later, share));
        prop_assert!(swing(position, share) <= swing(position.next_up(), share));
        prop_assert!(unswing(position, share) <= unswing(position.next_up(), share));
    }

    #[test]
    fn no_order_is_lost_next_to_a_step(step in -1_000_i32..1_000, share in numbers(0.001..0.999)) {
        let line = f64::from(step);
        let moment = swing(line, share);
        prop_assert!(swing(line.next_down(), share) <= moment);
        prop_assert!(moment <= swing(line.next_up(), share));
        prop_assert!(unswing(moment.next_down(), share) <= line);
        prop_assert!(line <= unswing(moment.next_up(), share));
    }

    #[test]
    fn no_moment_goes_past_the_end_of_its_pair(pair in -1_000_000_i32..1_000_000, share in numbers(0.001..0.999)) {
        for end in [f64::from(2 * pair), 0.0, 2.0] {
            for before in [end.next_down(), end - 1e-20, end - 1e-9] {
                prop_assert!(swing(before, share) <= end);
                prop_assert!(unswing(before, share) <= end);
            }
        }
    }

    #[test]
    fn swing_and_back_gives_the_same_position(position in numbers(-FAR..FAR), share in numbers(0.05..0.95)) {
        prop_assert!((unswing(swing(position, share), share) - position).abs() < 1e-8);
        prop_assert!((swing(unswing(position, share), share) - position).abs() < 1e-8);
    }

    #[test]
    fn a_whole_step_comes_back_exactly(step in -1_000_000_i32..1_000_000, share in numbers(0.001..0.999)) {
        let step = f64::from(step);
        prop_assert_eq!(unswing(swing(step, share), share), step);
    }

    #[test]
    fn a_pair_starts_where_it_did(pair in -1_000_000_i32..1_000_000, share in numbers(0.001..0.999)) {
        let start = f64::from(2 * pair);
        prop_assert_eq!(swing(start, share), start);
        prop_assert_eq!(unswing(start, share), start);
        prop_assert!((swing(start + 1.0, share) - start - 2.0 * share).abs() < 1e-9);
    }

    #[test]
    fn half_is_straight(position in numbers(-FAR..FAR)) {
        prop_assert_eq!(swing(position, 0.5), position);
        prop_assert_eq!(unswing(position, 0.5), position);
        // The formula says the same, next to a half.
        prop_assert!((swing(position, 0.5_f64.next_up()) - position).abs() < 1e-9);
        prop_assert!((unswing(position, 0.5_f64.next_up()) - position).abs() < 1e-9);
    }

    #[test]
    fn a_position_stays_in_its_loop(position in numbers(-FAR..FAR), start in numbers(-1_000.0..1_000.0), length in numbers(0.25..64.0)) {
        let looped = loop_position(position, start, length);
        prop_assert!(start <= looped && looped < start + length);
        prop_assert_eq!(loop_position(looped, start, length), looped);
        let rounds = (position - looped) / length;
        prop_assert!((rounds - rounds.round()).abs() < 1e-6);
    }

    #[test]
    fn a_loop_from_the_start_is_a_bar(position in -1_000_000_i32..1_000_000, length in 1_i32..64) {
        let (position, length) = (f64::from(position) / 8.0, f64::from(length) / 4.0);
        prop_assert_eq!(loop_position(position, 0.0, length), bar_and_beat(position, length).1);
    }

    #[test]
    fn nothing_panics_and_no_place_leaves_its_range(a in any::<f64>(), b in any::<f64>(), c in any::<f64>(), d in any::<f64>()) {
        let place = rotate_step(a, b, c);
        prop_assert!(place.is_nan() || (0.0..b).contains(&place));
        prop_assert!(!euclidean_hit(a, b, c, d) || c >= 1.0);
        let (repeat, part) = ratchet(a, b);
        prop_assert!(repeat.is_nan() || ((0.0..b).contains(&repeat) && (0.0..1.0).contains(&part)));
        let _ = (ratchet_position(a, b, c), swing(a, b), unswing(a, b));
        let looped = loop_position(a, b, c);
        prop_assert!(looped.is_nan() || looped >= b);
    }
}
