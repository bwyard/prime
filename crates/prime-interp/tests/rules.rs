//! What holds for every number.

#![expect(clippy::float_cmp, reason = "the values are exact")]

use prime_interp::*;
use proptest::prelude::*;
use random_numbers::numbers;

type Ease = fn(f32) -> f32;

/// A slow start, a slow end, and both.
const FAMILIES: [(&str, Ease, Ease, Ease); 9] = [
    ("quad", ease_in_quad, ease_out_quad, ease_in_out_quad),
    ("cubic", ease_in_cubic, ease_out_cubic, ease_in_out_cubic),
    ("quart", ease_in_quart, ease_out_quart, ease_in_out_quart),
    ("quint", ease_in_quint, ease_out_quint, ease_in_out_quint),
    ("sine", ease_in_sine, ease_out_sine, ease_in_out_sine),
    ("expo", ease_in_expo, ease_out_expo, ease_in_out_expo),
    ("circ", ease_in_circ, ease_out_circ, ease_in_out_circ),
    (
        "bounce",
        ease_in_bounce,
        ease_out_bounce,
        ease_in_out_bounce,
    ),
    (
        "elastic",
        ease_in_elastic,
        ease_out_elastic,
        ease_in_out_elastic,
    ),
];

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-3
}

/// How many steps a fade takes at 48 kHz, as a share of what was asked.
fn time_taken(from: f32, to: f32, seconds: u16) -> f64 {
    let asked = u32::from(seconds) * 48_000;
    let step = (to - from).abs() / (f32::from(seconds) * 48_000.0);
    let steps = std::iter::successors(Some(from), |&at| {
        (at != to).then(|| step_toward(at, to, step))
    })
    .take(asked as usize * 2)
    .count();
    (steps - 1) as f64 / f64::from(asked)
}

#[test]
fn a_fade_takes_as_long_as_the_documentation_says() {
    for (from, to) in [(0.0, 1.0), (1.0, 0.0), (440.0, 880.0)] {
        for seconds in [1, 2, 10] {
            let taken = time_taken(from, to, seconds);
            assert!((taken - 1.0).abs() < 0.005, "{from} {seconds}: {taken}");
        }
        assert!((time_taken(from, to, 120) - 1.0).abs() < 0.2);
    }
    assert!((time_taken(0.0, 1.0, 120) - 0.975).abs() < 0.001);
    assert!((time_taken(440.0, 880.0, 120) - 1.183).abs() < 0.001);
}

#[test]
fn every_easing_starts_at_zero_and_ends_at_one() {
    let back: [(&str, Ease); 2] = [("in back", ease_in_back), ("out back", ease_out_back)];
    let all = FAMILIES
        .iter()
        .flat_map(|(name, starts, ends, both)| [(*name, *starts), (*name, *ends), (*name, *both)])
        .chain(back);
    for (name, ease) in all {
        assert!(ease(0.0).abs() < 1e-6, "{name} starts at {}", ease(0.0));
        assert!(
            (ease(1.0) - 1.0).abs() < 1e-6,
            "{name} ends at {}",
            ease(1.0)
        );
    }
}

#[test]
fn a_range_without_length_has_no_places() {
    assert_eq!(repeat(3.0, 0.0), 0.0);
    assert_eq!(pingpong(3.0, 0.0), 0.0);
    assert_eq!(remap(3.0, 2.0, 2.0, 5.0, 9.0), 5.0);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    /// The end of a slow end is the start of a slow start, turned around.
    #[test]
    fn a_slow_end_is_a_slow_start_backwards(t in numbers(0.0_f32..=1.0)) {
        for (name, starts, ends, _) in FAMILIES {
            prop_assert!(close(ends(t), 1.0 - starts(1.0 - t)), "{name}");
        }
        prop_assert!(close(ease_out_back(t), 1.0 - ease_in_back(1.0 - t)), "back");
    }

    #[test]
    fn both_is_the_same_from_either_end(t in numbers(0.0_f32..=1.0)) {
        for (name, _, _, both) in FAMILIES {
            prop_assert!(close(both(t), 1.0 - both(1.0 - t)), "{name}");
        }
    }

    /// The elastic one swings at another speed, so it is left out.
    #[test]
    fn the_first_half_of_both_is_a_small_slow_start(t in numbers(0.0_f32..0.5)) {
        for (name, starts, _, both) in FAMILIES.into_iter().filter(|(name, ..)| *name != "elastic") {
            prop_assert!(close(both(t), starts(2.0 * t) / 2.0), "{name}");
        }
    }

    #[test]
    fn easings_that_do_not_swing_only_rise(a in numbers(0.0_f32..=1.0), b in numbers(0.0_f32..=1.0)) {
        let (early, late) = (a.min(b), a.max(b));
        for (name, starts, ends, both) in FAMILIES.into_iter().filter(|(name, ..)| !["elastic", "bounce"].contains(name)) {
            for ease in [starts, ends, both] {
                prop_assert!(ease(early) <= ease(late) + 1e-6, "{name}");
            }
        }
    }

    #[test]
    fn a_step_rises_once_from_zero_to_one(low in numbers(-9.0_f32..9.0), length in numbers(0.1_f32..9.0), a in numbers(-20.0_f32..20.0), b in numbers(-20.0_f32..20.0)) {
        let high = low + length;
        for step in [smoothstep, smootherstep] {
            prop_assert!(step(low, high, a.min(b)) <= step(low, high, a.max(b)) + 1e-6);
            prop_assert_eq!(step(low, high, low - 0.01), 0.0);
            prop_assert!((step(low, high, high + 0.01) - 1.0).abs() < 1e-6);
            prop_assert!(close(step(low, high, a), 1.0 - step(low, high, low + high - a)));
        }
    }

    #[test]
    fn a_place_in_a_range_is_found_again(a in numbers(-9.0_f32..9.0), length in numbers(0.1_f32..9.0), t in numbers(-2.0_f32..3.0), c in numbers(-9.0_f32..9.0)) {
        let b = a + length;
        prop_assert!(close(inv_lerp(a, b, lerp(a, b, t)), t));
        prop_assert!(close(remap(lerp(a, b, t), a, b, c, c - length), lerp(c, c - length, t)));
        prop_assert!((a - 1e-5..=b + 1e-5).contains(&lerp_clamped(a, b, t)));
    }

    #[test]
    fn a_step_never_goes_past(value in numbers(-9.0_f32..9.0), target in numbers(-9.0_f32..9.0), step in numbers(0.0_f32..3.0)) {
        let next = step_toward(value, target, step);
        prop_assert!((value.min(target)..=value.max(target)).contains(&next));
        prop_assert!((next - value).abs() <= step + 1e-5);
    }

    #[test]
    fn equal_steps_arrive_in_time(value in numbers(-9.0_f32..9.0), way in numbers(0.1_f32..9.0), steps in 1_u8..200) {
        let step = way / f32::from(steps);
        let walk = |target| (0..=steps).fold(value, |at, _| step_toward(at, target, step));
        prop_assert_eq!(walk(value + way), value + way);
        prop_assert_eq!(walk(value - way), value - way);
    }

    #[test]
    fn repeating_stays_in_the_range_and_comes_back(t in numbers(-50.0_f32..50.0), length in numbers(0.1_f32..9.0)) {
        let around = |a: f32, b: f32| { let d = (a - b).abs(); d.min((length - d).abs()) < 1e-3 };
        prop_assert!((-1e-5..=length + 1e-5).contains(&repeat(t, length)));
        prop_assert!(around(repeat(t + length, length), repeat(t, length)));
        prop_assert!((-1e-5..=length + 1e-5).contains(&pingpong(t, length)));
        prop_assert!(close(pingpong(-t, length), pingpong(t, length)));
        prop_assert!(close(pingpong(t + 2.0 * length, length), pingpong(t, length)));
    }
}
