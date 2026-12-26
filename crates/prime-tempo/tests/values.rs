//! Every function for many numbers, next to what it was. The TypeScript package is tested with the same file and gives
//! the same numbers to the last digit.

use prime_tempo::*;
use reference_values::{check_exact, exact_cases};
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
    let now = BTreeMap::from([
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
    ]);
    check_exact(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
