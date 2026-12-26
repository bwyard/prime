//! What holds for every signal.

#![expect(clippy::float_cmp, reason = "the values are exact")]

use glam::{vec2, vec3};
use prime_signal::*;
use proptest::prelude::*;
use random_numbers::numbers;

fn level() -> impl Strategy<Value = f32> {
    numbers(-5.0_f32..5.0)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    #[test]
    fn what_has_arrived_stays(at in level(), time in numbers(0.1_f32..3.0), dt in numbers(0.0_f32..1.0)) {
        prop_assert_eq!(smoothdamp(at, at, 0.0, time, dt), (at, 0.0));
        prop_assert_eq!(spring(at, 0.0, at, 100.0, 5.0, dt), (at, 0.0));
        prop_assert_eq!(low_pass(at, at, time, dt), at);
        prop_assert_eq!(high_pass(at, at, time, dt), (0.0, at));
    }

    #[test]
    fn no_time_changes_nothing(at in level(), to in level(), velocity in level()) {
        prop_assert_eq!(smoothdamp(at, to, velocity, 0.5, 0.0), (at, velocity));
        prop_assert_eq!(spring(at, velocity, to, 100.0, 5.0, 0.0), (at, velocity));
        prop_assert_eq!(low_pass(at, to, 0.5, 0.0), at);
    }

    #[test]
    fn from_rest_it_comes_nearer_and_never_goes_past(at in level(), to in level(), time in numbers(0.1_f32..3.0), dt in numbers(0.01_f32..0.5)) {
        let (next, velocity) = smoothdamp(at, to, 0.0, time, dt);
        prop_assert!((to - next) * (to - at) >= -1e-4 && (to - next).abs() <= (to - at).abs() + 1e-5);
        prop_assert!(velocity * (to - at) >= -1e-4);
    }

    #[test]
    fn two_short_steps_are_one_long_one(at in level(), to in level(), time in numbers(0.1_f32..3.0), dt in numbers(0.0_f32..1.0)) {
        let half = low_pass(low_pass(at, to, time, dt / 2.0), to, time, dt / 2.0);
        prop_assert!((half - low_pass(at, to, time, dt)).abs() < 1e-4);
        let (high, low) = high_pass(at, to, time, dt);
        prop_assert!((high + low - to).abs() < 1e-5);
    }

    #[test]
    fn every_side_moves_on_its_own(a in level(), b in level(), c in level(), d in level(), dt in numbers(0.0_f32..0.5)) {
        let (p, q, r) = (smoothdamp(a, b, c, 0.5, dt), smoothdamp(b, c, d, 0.5, dt), smoothdamp(c, d, a, 0.5, dt));
        prop_assert_eq!(smoothdamp_vec2(vec2(a, b), vec2(b, c), vec2(c, d), 0.5, dt), (vec2(p.0, q.0), vec2(p.1, q.1)));
        prop_assert_eq!(smoothdamp_vec3(vec3(a, b, c), vec3(b, c, d), vec3(c, d, a), 0.5, dt), (vec3(p.0, q.0, r.0), vec3(p.1, q.1, r.1)));
        let (p, q, r) = (spring(a, b, c, 30.0, 2.0, dt), spring(b, c, d, 30.0, 2.0, dt), spring(c, d, a, 30.0, 2.0, dt));
        prop_assert_eq!(spring_vec2(vec2(a, b), vec2(b, c), vec2(c, d), 30.0, 2.0, dt), (vec2(p.0, q.0), vec2(p.1, q.1)));
        prop_assert_eq!(spring_vec3(vec3(a, b, c), vec3(b, c, d), vec3(c, d, a), 30.0, 2.0, dt), (vec3(p.0, q.0, r.0), vec3(p.1, q.1, r.1)));
    }

    #[test]
    fn a_stick_is_the_same_both_ways_and_only_rises(a in numbers(-1.5_f32..1.5), b in numbers(-1.5_f32..1.5), zone in numbers(0.0_f32..0.875), curve in numbers(0.25_f32..4.0)) {
        prop_assert_eq!(deadzone(-a, zone, curve), -deadzone(a, zone, curve));
        prop_assert!(deadzone(a.min(b), zone, curve) <= deadzone(a.max(b), zone, curve));
        prop_assert!(a.abs() >= zone || deadzone(a, zone, curve) == 0.0);
        prop_assert!((deadzone(1.0, zone, curve) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn a_filter_splits_its_input_and_keeps_what_has_settled(band in level(), low in level(), input in level(), cutoff in numbers(1.0_f32..23_000.0), q in numbers(0.1_f32..20.0)) {
        let (out, next) = svf_step(SvfState { band, low }, input, cutoff, q, 48_000.0);
        let size = 1.0 + out.low.abs() + (out.band / q).abs() + out.high.abs();
        prop_assert!((out.low + out.band / q + out.high - input).abs() < 1e-5 * size);
        // The outputs lie halfway between the state before and after.
        prop_assert!((next.band + band - 2.0 * out.band).abs() < 1e-5 * size * (1.0 + q));
        prop_assert!((next.low + low - 2.0 * out.low).abs() < 1e-5 * size);
        let settled = SvfState { band: 0.0, low: input };
        let (out, next) = svf_step(settled, input, cutoff, q, 48_000.0);
        prop_assert_eq!((out.low, out.band, out.high, next), (input, 0.0, 0.0, settled));
    }
}
