//! Every function for many numbers, next to what it was. The TypeScript package is tested with the same file, without
//! the functions that are only in Rust, and gives the same numbers to the last digit.

use prime_tempo::*;
use reference_values::{ExactCase, check_exact, exact_cases};
use std::collections::BTreeMap;
use std::path::Path;

/// Before the start and after it, a whole number of beats, and so close to a line that it cannot be told apart.
const BEATS: [f64; 13] = [
    -200_000.3, -8.0, -7.77, -4.0, -2.5, -0.5, -1e-20, -0.0, 0.0, 1e-20, 0.5, 4.0, 200_000.3,
];

fn beats_and<T: Copy, const N: usize>(
    others: &[T],
    numbers: impl Fn(f64, T) -> [f64; N],
) -> Vec<[f64; N]> {
    BEATS
        .iter()
        .flat_map(|&beats| others.iter().map(move |&other| (beats, other)))
        .map(|(beats, other)| numbers(beats, other))
        .collect()
}

/// Names of functions with their results.
type Results = Vec<(&'static str, Vec<ExactCase>)>;

fn steps_and_repeats() -> Results {
    // Every step of three rounds, one before the start.
    let loops = [
        [3.0, 8.0, 0.0],
        [5.0, 8.0, -2.0],
        [7.0, 12.0, 17.0],
        [0.0, 4.0, 0.0],
        [9.0, 4.0, 1.0],
        [3.0, 0.0, 0.0],
        [-1.0, 4.0, 0.0],
        [1e300, 4.0, 0.0],
        [3.7, 8.9, 1.9],
    ];
    let loops = loops
        .iter()
        .flat_map(|&[hits, steps, rotation]| {
            (-12_i32..24).map(move |step| [step.into(), hits, steps, rotation])
        })
        .collect::<Vec<_>>();
    let rotations = [
        [1e300, 7.0, 3.0],
        [3.0, 7.0, -1e300],
        [-0.0, 4.0, 0.0],
        [-8.0, 4.0, 0.0],
        [-0.5, 4.9, 1.9],
    ];
    let repeats = beats_and(&[1.0, 3.0, 4.0, 49.0], |position, repeats| {
        [position, repeats]
    });
    vec![
        (
            "ticks_to_bpm",
            exact_cases(
                32,
                0.01,
                2.0,
                &[],
                |[first, second, third, fourth, per_beat]| {
                    let times = [0.0, first, second, third, fourth]
                        .iter()
                        .scan(0.0, |time, step| {
                            *time += step;
                            Some(*time)
                        })
                        .collect::<Vec<_>>();
                    vec![ticks_to_bpm(&times, per_beat).unwrap_or(f64::NAN)]
                },
            ),
        ),
        (
            "euclidean_hit",
            exact_cases(48, 0.0, 16.0, &loops, |[step, hits, steps, rotation]| {
                vec![euclidean_hit(step, hits, steps, rotation).into()]
            }),
        ),
        (
            "rotate_step",
            exact_cases(32, 1.0, 40.0, &rotations, |[step, steps, rotation]| {
                vec![rotate_step(step, steps, rotation)]
            }),
        ),
        (
            "ratchet",
            exact_cases(32, 1.0, 9.0, &repeats, |[position, repeats]| {
                let (repeat, place) = ratchet(position, repeats);
                vec![repeat, place]
            }),
        ),
        (
            "ratchet, at the start of a repeat",
            exact_cases(48, 1.0, 50.0, &[], |[step, repeat, repeats]| {
                let (repeat, place) = ratchet(
                    ratchet_position(step.floor(), repeat.floor(), repeats),
                    repeats,
                );
                vec![repeat, place]
            }),
        ),
        (
            "ratchet_position",
            exact_cases(
                16,
                1.0,
                9.0,
                &[[-1.0, 2.0, 3.0], [200_000.0, 48.0, 49.0]],
                |[step, repeat, repeats]| vec![ratchet_position(step, repeat, repeats)],
            ),
        ),
    ]
}

fn swing_and_loops() -> Results {
    let shares = beats_and(
        &[0.5, 0.54, 2.0 / 3.0, 0.75, 0.3, 0.999],
        |position, share| [position, share],
    );
    let loops = beats_and(
        &[(0.0, 4.0), (1.5, 2.5), (-3.3, 0.7), (100.0, 7.0 / 3.0)],
        |position, (start, length)| [position, start, length],
    );
    vec![
        (
            "swing",
            exact_cases(32, 0.001, 0.999, &shares, |[position, share]| {
                vec![swing(position, share)]
            }),
        ),
        (
            "unswing",
            exact_cases(32, 0.001, 0.999, &shares, |[position, share]| {
                vec![unswing(position, share)]
            }),
        ),
        (
            "unswing, of a swung step",
            exact_cases(32, 0.001, 0.999, &[], |[step, share]| {
                let step = (step * 1_000.0).floor();
                vec![swing(step, share), unswing(swing(step, share), share)]
            }),
        ),
        (
            "loop_position",
            exact_cases(32, 0.5, 40.0, &loops, |[position, start, length]| {
                vec![loop_position(position, start, length)]
            }),
        ),
        (
            "loop_position, far before the start",
            exact_cases(16, 0.5, 40.0, &[], |[position, start, length]| {
                vec![loop_position(-1_000.0 * position, start, length)]
            }),
        ),
    ]
}

fn check_with_rhythm<const N: usize>(time: [(&'static str, Vec<ExactCase>); N]) {
    let now = time
        .into_iter()
        .chain(steps_and_repeats())
        .chain(swing_and_loops())
        .collect::<BTreeMap<_, _>>();
    check_exact(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}

#[test]
fn the_results_are_what_they_were() {
    let tempo = beats_and(&[120.0, 174.0], |beats, bpm| [beats, bpm]);
    let tempo_and_rate = beats_and(
        &[(120.0, 48_000.0), (174.0, 44_100.0)],
        |beats, (bpm, rate)| [beats, bpm, rate],
    );
    let bars = beats_and(&[4.0, 3.0, 3.5, 0.7, 7.0 / 3.0], |beats, per_bar| {
        [beats, per_bar]
    });
    let just_below = 0.5_f64.next_down();
    let ticks = [
        beats_and(&[1.0, 24.0, 960.0], |beats, per_beat| [beats, per_beat]),
        vec![
            [just_below, 1.0],
            [-just_below, 1.0],
            [0.5_f64.next_up(), 1.0],
            [-1.5, 1.0],
            [2.5, 1.0],
            [-0.5_f64.next_up(), 1.0],
            // From here on every number is whole, and a half that is added gets lost.
            [4_503_599_627_370_497.0, 1.0],
        ],
    ]
    .concat();
    let time = [
        (
            "beats_to_seconds",
            exact_cases(16, 1.0, 500.0, &tempo, |[beats, bpm]| {
                vec![beats_to_seconds(beats, bpm)]
            }),
        ),
        (
            "seconds_to_beats",
            exact_cases(16, 1.0, 500.0, &tempo, |[seconds, bpm]| {
                vec![seconds_to_beats(seconds, bpm)]
            }),
        ),
        (
            "samples_per_beat",
            exact_cases(16, 1.0, 50_000.0, &[[174.0, 44_100.0]], |[bpm, rate]| {
                vec![samples_per_beat(bpm, rate)]
            }),
        ),
        (
            "beats_to_samples",
            exact_cases(16, 1.0, 500.0, &tempo_and_rate, |[beats, bpm, rate]| {
                vec![beats_to_samples(beats, bpm, rate)]
            }),
        ),
        (
            "samples_to_beats",
            exact_cases(16, 1.0, 500.0, &tempo_and_rate, |[samples, bpm, rate]| {
                vec![samples_to_beats(samples, bpm, rate)]
            }),
        ),
        (
            "beats_to_ticks",
            exact_cases(16, 1.0, 500.0, &ticks, |[beats, per_beat]| {
                vec![beats_to_ticks(beats, per_beat)]
            }),
        ),
        (
            "beats_to_nearest_tick",
            exact_cases(16, 1.0, 500.0, &ticks, |[beats, per_beat]| {
                vec![beats_to_nearest_tick(beats, per_beat)]
            }),
        ),
        (
            "ticks_to_beats",
            exact_cases(16, 1.0, 500.0, &ticks, |[ticks, per_beat]| {
                vec![ticks_to_beats(ticks, per_beat)]
            }),
        ),
        (
            "bar_and_beat",
            exact_cases(48, 0.0, 9.0, &bars, |[beats, per_bar]| {
                let (bar, beat) = bar_and_beat(beats, per_bar);
                vec![bar, beat]
            }),
        ),
        (
            "bar_and_beat, before the start",
            exact_cases(48, 0.0, 9.0, &[], |[beats, per_bar]| {
                let (bar, beat) = bar_and_beat(-20.0 * beats, per_bar);
                vec![bar, beat]
            }),
        ),
        (
            "beats_at",
            exact_cases(
                16,
                0.0,
                9.0,
                &[[-1.0, 3.0, 4.0], [-7.0, 0.25, 3.5], [-0.0, 0.0, 4.0]],
                |[bar, beat, per_bar]| vec![beats_at(bar, beat, per_bar)],
            ),
        ),
    ];
    check_with_rhythm(time);
}
