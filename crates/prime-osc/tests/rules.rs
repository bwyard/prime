//! What holds for every wave.

#![expect(clippy::float_cmp, reason = "the values are exact")]

use prime_osc::*;
use proptest::prelude::*;
use random_numbers::numbers;

const RATE: f32 = 48_000.0;

/// On the corner itself, the four-sample curve is 7/15 of a sample of slope away from the sharp one.
#[test]
fn a_triangle_is_rounded_at_its_corner_by_the_known_amount() {
    let step = 0.1;
    let (corner, next) = triangle_step(0.15, step * RATE, RATE);
    assert!((next - 0.25).abs() < 1e-6);
    let sharp = lfo_triangle(0.25);
    assert!(
        ((sharp - corner).abs() - 4.0 * step * 7.0 / 15.0).abs() < 1e-4,
        "{corner}"
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    /// Whole turns, so that nothing of a turn is left over in the mean.
    #[test]
    fn a_centered_pulse_has_no_constant_part(turns in 1_u16..40, width in numbers(-0.5_f32..1.5)) {
        let samples = 4_800_u16;
        let freq = f32::from(turns) * 10.0;
        let (sum, _) = (0..samples).fold((0.0_f64, 0.0), |(sum, phase), _| {
            let (y, next) = centered_pulse_step(phase, freq, RATE, width);
            (sum + f64::from(y), next)
        });
        prop_assert!((sum / f64::from(samples)).abs() < 2e-3, "{}", sum / f64::from(samples));
    }

    /// The band-limited waves are the plain ones, except within two steps of an edge.
    #[test]
    fn away_from_its_edges_a_wave_is_the_plain_one(phase in numbers(0.0_f32..1.0), freq in numbers(20.0_f32..5_000.0), width in numbers(0.25_f32..0.75)) {
        let step = freq / RATE;
        let edge = |at: f32, next: f32| { let d = (next - at).abs(); d.min(1.0 - d) < step * 2.01 };
        let (saw, next) = saw_step(phase, freq, RATE);
        prop_assert!(edge(0.0, next) || (saw - (2.0 * next - 1.0)).abs() < 1e-4, "{saw} at {next}");
        let (pulse, next) = pulse_step(phase, freq, RATE, width);
        prop_assert!(edge(0.0, next) || edge(width, next) || pulse == if next < width { 1.0 } else { -1.0 }, "{pulse} at {next}");
        prop_assert!(saw.abs() <= 1.001 && pulse.abs() <= 1.001);
    }

    #[test]
    fn a_wave_comes_round_after_one_turn(phase in numbers(0.0_f32..1.0)) {
        for wave in [lfo_sine, lfo_triangle, lfo_cosine] {
            prop_assert!((wave(phase) - wave(phase + 1.0)).abs() < 1e-4);
            // The second half is the first one upside down.
            prop_assert!((wave(phase) + wave(phase + 0.5)).abs() < 1e-4);
        }
        prop_assert!((lfo_cosine(phase) - lfo_sine(phase + 0.25)).abs() < 1e-4);
    }

    #[test]
    fn a_band_limited_wave_stays_in_bounds_and_moves_by_its_step(phase in numbers(0.0_f32..1.0), freq in numbers(-10_000.0_f32..60_000.0), width in numbers(-0.5_f32..1.5)) {
        let step = (freq / RATE).clamp(0.0, 0.5);
        for (y, next) in [saw_step(phase, freq, RATE), pulse_step(phase, freq, RATE, width), triangle_step(phase, freq, RATE)] {
            prop_assert!((0.0..1.0).contains(&next) && (next - (phase + step)).rem_euclid(1.0).min((phase + step - next).rem_euclid(1.0)) < 1e-6);
            prop_assert!(y.is_finite() && y.abs() < 2.001, "{y}");
        }
        prop_assert!(triangle_step(phase, freq, RATE).0.abs() < 1.001);
    }

    #[test]
    fn a_curve_only_rises_and_stays_above_the_line(a in numbers(-0.5_f32..1.5), b in numbers(-0.5_f32..1.5), bend in numbers(-1.0_f32..40.0)) {
        prop_assert!(exp_curve(a.min(b), bend) <= exp_curve(a.max(b), bend) + 1e-6);
        prop_assert!(exp_curve(a, bend) >= a.clamp(0.0, 1.0) - 1e-6 && exp_curve(a, bend) <= 1.0 + 1e-6);
    }

    #[test]
    fn a_glide_is_the_same_way_back(from in numbers(20.0_f32..20_000.0), to in numbers(20.0_f32..20_000.0), t in numbers(0.0_f32..1.0)) {
        let here = glide(from, to, t);
        prop_assert!((here / glide(to, from, 1.0 - t) - 1.0).abs() < 1e-4);
        prop_assert!(here >= from.min(to) * 0.9999 && here <= from.max(to) * 1.0001);
    }

    #[test]
    fn an_envelope_stays_between_nothing_and_all(attack in numbers(0.0_f32..0.5), decay in numbers(0.0_f32..0.5), sustain in numbers(0.0_f32..1.0), release in numbers(0.0_f32..0.5), bend in numbers(0.0_f32..20.0)) {
        let params = AdsrParams { attack, decay, sustain, release };
        let mut state = AdsrState::IDLE;
        for n in 0..40 {
            let (bent, next) = adsr_curve_step(state, &params, bend, n < 25, 0.05);
            let (plain, plain_next) = adsr_step(state, &params, n < 25, 0.05);
            prop_assert!((-1e-6..=1.0 + 1e-6).contains(&bent) && bent <= plain + 1e-6);
            prop_assert_eq!((next.stage, next.elapsed), (plain_next.stage, plain_next.elapsed));
            state = next;
        }
        prop_assert_eq!(state, AdsrState::IDLE);
    }
}
