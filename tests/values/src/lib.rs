//! Results of the crates that are stored in a file, so that none changes without anybody noticing. The TypeScript
//! packages are tested with the same files.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::str::FromStr;
use std::{env, fs, path::Path};

/// What a function is called with, and what it returns.
pub type Case = (Vec<f32>, Vec<f32>);

/// Like [`Case`], for functions whose result is the same number on every computer and in every language.
pub type ExactCase = (Vec<f64>, Vec<f64>);

/// The results of `function` for `count` sets of `N` numbers that fill the space from `low` to `high` evenly, without a
/// pattern.
///
/// # Panics
/// With more than six numbers.
#[must_use]
pub fn cases<const N: usize>(
    count: u16,
    low: f32,
    high: f32,
    function: impl Fn([f32; N]) -> Vec<f32>,
) -> Vec<Case> {
    spread(count, f64::from(low), f64::from(high))
        .map(|given: [f32; N]| (given.to_vec(), function(given)))
        .collect()
}

/// Like [`cases`], and for the numbers in `also` too.
///
/// # Panics
/// With more than six numbers.
#[must_use]
pub fn exact_cases<const N: usize>(
    count: u16,
    low: f64,
    high: f64,
    also: &[[f64; N]],
    function: impl Fn([f64; N]) -> Vec<f64>,
) -> Vec<ExactCase> {
    also.iter()
        .copied()
        .chain(spread(count, low, high))
        .map(|given| (given.to_vec(), function(given)))
        .collect()
}

type Cases<T> = Vec<(Vec<T>, Vec<T>)>;

fn spread<const N: usize, T: FromStr<Err: Debug>>(
    count: u16,
    low: f64,
    high: f64,
) -> impl Iterator<Item = [T; N]> {
    // Steps by the fractions of the roots of small primes never meet.
    const STEPS: [f64; 6] = [
        0.414_213_56,
        0.732_050_8,
        0.236_067_98,
        0.645_751_3,
        0.316_624_79,
        0.605_551_28,
    ];
    let steps = STEPS.first_chunk::<N>().expect("at most six numbers");
    (1..=count).map(move |n| {
        steps.map(|step| {
            let share = (f64::from(n) * step).fract();
            // A few digits, so that the file is short and every language reads the same number.
            let place = low + share * (high - low);
            format!("{place:.3}").parse().expect("a number")
        })
    })
}

/// Compares every function with the file, or writes the file when `PRIME_UPDATE` is set.
///
/// # Panics
/// When a result differs by more than the rounding of another computer, or a function or a case is missing.
pub fn check(file: &Path, now: &BTreeMap<&str, Vec<Case>>) {
    let before = serde_json::from_str(&stored(file, now)).expect("cases");
    compare(&before, now, |a, b| {
        (a - b).abs() <= 1e-5 * a.abs().max(b.abs()).max(1.0)
    });
}

/// Like [`check`], and no result may differ at all, not even in the sign of a zero.
///
/// # Panics
/// When a result differs, or a function or a case is missing.
pub fn check_exact(file: &Path, now: &BTreeMap<&str, Vec<ExactCase>>) {
    let before = serde_json::from_str(&stored(file, now)).expect("cases");
    compare(&before, now, |a, b| a.to_bits() == b.to_bits());
}

fn stored<T: Debug>(file: &Path, now: &BTreeMap<&str, Cases<T>>) -> String {
    if env::var_os("PRIME_UPDATE").is_some() {
        fs::write(file, written(now)).expect("a writable file");
    }
    fs::read_to_string(file).expect("a stored file")
}

fn compare<T: Debug + PartialEq>(
    before: &BTreeMap<String, Cases<T>>,
    now: &BTreeMap<&str, Cases<T>>,
    close: fn(&T, &T) -> bool,
) {
    assert!(
        before.keys().eq(now.keys()),
        "functions were added or removed: set PRIME_UPDATE"
    );
    let changed: Vec<String> = now
        .iter()
        .zip(before.values())
        .flat_map(|((name, now), before)| {
            assert_eq!(
                now.len(),
                before.len(),
                "{name}: cases were added or removed"
            );
            now.iter()
                .zip(before)
                .filter(|(now, was)| {
                    let close = |(a, b): (&T, &T)| close(a, b);
                    now.0 != was.0
                        || now.1.len() != was.1.len()
                        || !now.1.iter().zip(&was.1).all(close)
                })
                .map(move |((given, now), was)| {
                    format!("{name}({given:?}) is {now:?}, was {:?}", was.1)
                })
        })
        .collect();
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

/// One line for each case, so that a change is easy to read.
fn written<T: Debug>(all: &BTreeMap<&str, Cases<T>>) -> String {
    let functions: Vec<String> = all
        .iter()
        .map(|(name, cases)| {
            let cases: Vec<String> = cases
                .iter()
                .map(|(given, result)| format!("    [{given:?}, {result:?}]"))
                .collect();
            format!("  \"{name}\": [\n{}\n  ]", cases.join(",\n"))
        })
        .collect();
    format!("{{\n{}\n}}\n", functions.join(",\n"))
}
