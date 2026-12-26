//! Results of the crates that are stored in a file, so that none changes without anybody noticing. The TypeScript
//! packages are tested with the same files.

#![forbid(unsafe_code)]
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "a failure here is a failed test"
)]

use std::collections::BTreeMap;
use std::{env, fs, path::Path};

/// What a function is called with, and what it returns.
pub type Case = (Vec<f32>, Vec<f32>);

/// `count` places in `sides` dimensions that fill the space from `low` to `high` evenly, without a pattern.
///
/// # Panics
/// With more than six dimensions.
#[must_use]
pub fn places(count: u16, low: f32, high: f32, sides: usize) -> Vec<Vec<f32>> {
    // Steps by the fractions of the roots of small primes never meet.
    const STEPS: [f64; 6] = [
        0.414_213_56,
        0.732_050_8,
        0.236_067_98,
        0.645_751_3,
        0.316_624_79,
        0.605_551_28,
    ];
    let steps = STEPS.get(..sides).expect("at most six dimensions");
    (1..=count)
        .map(|n| {
            steps
                .iter()
                .map(|step| {
                    let share = (f64::from(n) * step).fract();
                    // A few digits, so that the file is short and every language reads the same number.
                    let place = f64::from(low) + share * f64::from(high - low);
                    format!("{place:.3}").parse().expect("a number")
                })
                .collect()
        })
        .collect()
}

/// Compares every function with the file, or writes the file when `PRIME_UPDATE` is set.
///
/// # Panics
/// When a result differs by more than the rounding of another computer, or a function or a case is missing.
pub fn check(file: &Path, now: &BTreeMap<&str, Vec<Case>>) {
    if env::var_os("PRIME_UPDATE").is_some() {
        fs::write(file, written(now)).expect("a writable file");
    }
    let text = fs::read_to_string(file).expect("a stored file");
    let before: BTreeMap<String, Vec<Case>> = serde_json::from_str(&text).expect("cases");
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
                .filter(|(now, was)| !same(now, was))
                .map(move |((given, now), was)| {
                    format!("{name}({given:?}) is {now:?}, was {:?}", was.1)
                })
        })
        .collect();
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

fn same((given, now): &Case, (given_before, was): &Case) -> bool {
    let close = |(a, b): (&f32, &f32)| (a - b).abs() <= 1e-5 * a.abs().max(b.abs()).max(1.0);
    given == given_before && now.len() == was.len() && now.iter().zip(was).all(close)
}

/// One line for each case, so that a change is easy to read.
fn written(all: &BTreeMap<&str, Vec<Case>>) -> String {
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
