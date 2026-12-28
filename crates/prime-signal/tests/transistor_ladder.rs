//! The ladder that bends in every stage, against its circuit on paper and next to the ladder that bends once.

mod ladders;

use ladders::{RATE, Step, heard, loudest, ring, sine};
use prime_signal::{LadderState, ladder_step, transistor_ladder_step};
use proptest::prelude::*;
use random_numbers::numbers;
use std::f64::consts::TAU;

#[test]
fn a_quiet_sound_is_filtered_as_on_paper() {
    ladders::check_quiet_sounds(transistor_ladder_step);
}

#[test]
fn it_falls_by_24_and_12_decibels_in_each_octave() {
    ladders::check_slopes(transistor_ladder_step);
}

/// Sample by sample, with a sound of 0.01 that has a jump in it.
#[test]
fn a_quiet_sound_comes_out_as_from_the_ladder_that_bends_once() {
    let square = |n: u32| if n % 200 < 100 { 0.01 } else { -0.01 };
    for (cutoff, resonance) in [
        (200.0, 0.0),
        (1_000.0, 0.9),
        (12_000.0, 0.5),
        (23_000.0, 0.2),
    ] {
        let (here, there) = (
            heard(transistor_ladder_step, square, cutoff, resonance, 9_600),
            heard(ladder_step, square, cutoff, resonance, 9_600),
        );
        let apart = here.iter().zip(&there).fold(0.0_f32, |most, (a, b)| {
            most.max((a.low_12 - b.low_12).abs())
                .max((a.low_24 - b.low_24).abs())
        });
        assert!(apart < 1e-6, "{apart} at {cutoff}, {resonance}");
    }
}

#[test]
fn it_sings_as_loud_as_its_documentation_says() {
    ladders::check_loudness(transistor_ladder_step);
}

/// The louder it sings, the flatter, and a higher cutoff makes up for most of it.
#[test]
fn it_sings_as_flat_as_its_documentation_says() {
    for cutoff in [110.0, 1_000.0, 5_000.0] {
        for (resonance, flat, left) in [(1.05, 1.1, 0.2), (1.1, 2.0, 0.2), (1.25, 4.0, 1.3)] {
            let off = |cutoff_now| {
                100.0
                    * (ladders::pitch(&ring(transistor_ladder_step, cutoff_now, resonance))
                        / cutoff
                        - 1.0)
            };
            let (plain, helped) = (off(cutoff), off(cutoff * (1.0 + (resonance - 1.0) / 5.0)));
            assert!(
                (plain + flat).abs() < 0.4,
                "{plain} % at {cutoff}, {resonance}"
            );
            assert!(helped.abs() < left, "{helped} % at {cutoff}, {resonance}");
        }
    }
}

#[test]
fn below_a_resonance_of_1_it_dies_away() {
    for cutoff in [110.0, 1_000.0, 5_000.0] {
        assert!(loudest(&ring(transistor_ladder_step, cutoff, 0.9)) < 1e-4);
    }
}

/// The level of one partial in 100 ms, in decibels.
fn level(sound: &[f64], hz: usize) -> f64 {
    let (re, im) = sound
        .iter()
        .enumerate()
        .fold((0.0, 0.0), |(re, im), (n, x)| {
            let angle = TAU * ((hz / 10 * n) % sound.len()) as f64 / sound.len() as f64;
            (re + x * angle.cos(), im - x * angle.sin())
        });
    20.0 * (2.0 * re.hypot(im) / sound.len() as f64).log10()
}

/// 100 ms of a sine through a filter that has settled.
fn filtered(step: Step, hz: u32, loud: f64, cutoff: f32, resonance: f32) -> Vec<f64> {
    heard(step, sine(f64::from(hz), loud), cutoff, resonance, 9_600)
        .iter()
        .skip(4_800)
        .map(|out| f64::from(out.low_24))
        .collect()
}

/// The same from the four equations, 16 times per sample with the rule of Runge and Kutta.
fn from_the_circuit(hz: u32, loud: f64, cutoff: f64, resonance: f64) -> Vec<f64> {
    let dt = 1.0 / (16.0 * 48_000.0);
    let slope = |y: [f64; 4], time: f64| {
        let input = loud * (TAU * f64::from(hz) * time).sin();
        let [y1, y2, y3, y4] = y;
        let [into, y1, y2, y3, y4] = [input - 4.0 * resonance * y4, y1, y2, y3, y4].map(f64::tanh);
        [into - y1, y1 - y2, y2 - y3, y3 - y4].map(|x| TAU * cutoff * x)
    };
    let along = |[y1, y2, y3, y4]: [f64; 4], by: [f64; 4], time: f64| {
        let [a, b, c, d] = by.map(|slope| slope * time);
        [y1 + a, y2 + b, y3 + c, y4 + d]
    };
    (0..9_600 * 16_u32)
        .scan([0.0; 4], |y, n| {
            let (before, time) = (*y, f64::from(n) * dt);
            let a = slope(before, time);
            let b = slope(along(before, a, dt / 2.0), time + dt / 2.0);
            let c = slope(along(before, b, dt / 2.0), time + dt / 2.0);
            let d = slope(along(before, c, dt), time + dt);
            *y = [(a, 6.0), (b, 3.0), (c, 3.0), (d, 6.0)]
                .into_iter()
                .fold(before, |y, (slope, part)| along(y, slope, dt / part));
            let [.., last] = before;
            Some(last)
        })
        .step_by(16)
        .skip(4_800)
        .collect()
}

#[test]
fn a_loud_sound_has_the_overtones_of_the_circuit() {
    for (hz, loud, cutoff, resonance, apart) in [
        (110, 1.0, 1_000.0, 0.0, 0.1),
        (110, 4.0, 1_000.0, 0.5, 0.1),
        (440, 2.0, 5_000.0, 0.0, 0.1),
        (1_010, 2.0, 3_000.0, 0.5, 0.7),
    ] {
        let here = filtered(transistor_ladder_step, hz, loud, cutoff, resonance);
        let circuit = from_the_circuit(hz, loud, f64::from(cutoff), f64::from(resonance));
        for overtone in [1, 3, 5] {
            let at = hz as usize * overtone;
            let (here, circuit) = (level(&here, at), level(&circuit, at));
            assert!(
                (here - circuit).abs() < apart,
                "{at} Hz: {here}, not {circuit}"
            );
        }
    }
}

#[test]
fn a_loud_sound_gets_more_overtones_than_from_the_ladder_that_bends_once() {
    for (step, claimed) in [
        (transistor_ladder_step as Step, [-21.0, -34.0, -46.0]),
        (ladder_step, [-25.0, -50.0, -74.0]),
    ] {
        let sound = filtered(step, 110, 1.0, 1_000.0, 0.0);
        for (hz, claimed) in [330, 550, 770].into_iter().zip(claimed) {
            let below = level(&sound, hz) - level(&sound, 110);
            assert!(
                (below - claimed).abs() < 0.6,
                "{hz} Hz: {below}, not {claimed}"
            );
        }
    }
}

/// The ladder that bends once stops at 1.
#[test]
fn a_constant_comes_through_as_it_is() {
    for loud in [0.1, 1.0, 3.0] {
        let end = |step| heard(step, |_| loud, 1_000.0, 0.0, 48_000)[47_999].low_24;
        assert!((end(transistor_ladder_step) - loud).abs() < 1e-3 * loud);
        assert!((end(ladder_step) - loud.tanh()).abs() < 1e-3);
    }
}

/// The loudest partial below 10 kHz that does not belong to the tone, below the loudest that does.
fn false_tones(step: Step, hz: u32, loud: f64, cutoff: f32) -> f64 {
    let sound = filtered(step, hz, loud, cutoff, 0.0);
    let loudest = |belongs: bool| {
        (1..1_000)
            .map(|n| n * 10)
            .filter(|at| (at % hz as usize == 0) == belongs)
            .map(|at| level(&sound, at))
            .fold(f64::MIN, f64::max)
    };
    loudest(false) - loudest(true)
}

#[test]
fn its_false_tones_are_as_loud_as_its_documentation_says() {
    let bends = transistor_ladder_step as Step;
    for (step, hz, loud, claimed) in [
        (bends, 1_010, 4.0, -60.0),
        (bends, 2_110, 4.0, -44.0),
        (bends, 5_010, 1.0, -68.0),
        (bends, 5_010, 4.0, -27.0),
        (ladder_step, 2_110, 4.0, -66.0),
        (ladder_step, 5_010, 4.0, -32.0),
    ] {
        let heard = false_tones(step, hz, loud, 20_000.0);
        assert!(
            (heard - claimed).abs() < 1.0,
            "{hz} Hz, {loud}: {heard} dB, not {claimed}"
        );
    }
    for (step, hz, loud) in [
        (bends, 1_010, 1.0),
        (bends, 2_110, 1.0),
        (ladder_step, 1_010, 4.0),
    ] {
        assert!(
            false_tones(step, hz, loud, 20_000.0) < -100.0,
            "{hz} Hz, {loud}"
        );
    }
}

#[test]
fn a_sample_rate_that_makes_no_sense_gives_numbers_all_the_same() {
    ladders::check_strange_sample_rates(transistor_ladder_step);
}

#[test]
fn an_infinite_input_gives_numbers_all_the_same() {
    let ends = |loud: f32| {
        let input = |n| if n % 7 < 4 { loud } else { -loud };
        heard(transistor_ladder_step, input, 9_000.0, 1.25, 1_000)
    };
    let sound = ends(f32::INFINITY);
    assert!(
        sound
            .iter()
            .all(|out| out.low_12.is_finite() && out.low_24.is_finite())
    );
    assert_eq!(sound, ends(f32::MAX));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// With everything turned at every sample.
    #[test]
    fn it_never_runs_away(loud in numbers(0.0_f32..100.0), low in numbers(-10.0_f32..12_000.0), high in numbers(-10.0_f32..12_000.0), resonance in numbers(-1.0_f32..3.0), every in 1_u16..50) {
        let mut state = LadderState::REST;
        for n in 0..2_000_u16 {
            let input = if n % (2 * every) < every { loud } else { -loud };
            let cutoff = if n % 3 == 0 { low } else { high };
            let (output, next) = transistor_ladder_step(state, input, cutoff, resonance, RATE);
            prop_assert!(output.low_12.abs() <= loud.max(1.0) && output.low_24.abs() <= loud.max(1.0), "{output:?}");
            state = next;
        }
    }

    #[test]
    fn it_stays_finite_up_to_half_the_sample_rate(loud in numbers(0.0_f32..100.0), low in numbers(1.0_f32..100_000.0), high in numbers(12_000.0_f32..100_000.0), resonance in numbers(0.0_f32..3.0), every in 1_u16..50) {
        let mut state = LadderState::REST;
        for n in 0..2_000_u16 {
            let input = if n % (2 * every) < every { loud } else { -loud };
            let cutoff = if n % 3 == 0 { low } else { high };
            let (output, next) = transistor_ladder_step(state, input, cutoff, resonance, RATE);
            prop_assert!(output.low_12.abs() < 40.0 && output.low_24.abs() < 40.0, "{output:?}");
            state = next;
        }
    }
}
