//! The numbers stay in their range and fill it, and nothing uses the ranges that crash.

#![expect(clippy::float_cmp, reason = "the values are exact")]

use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::TestRunner;
use random_numbers::numbers;
use std::fs;
use std::path::{Path, PathBuf};

fn draws(strategy: &impl Strategy<Value = f32>, count: usize) -> Vec<f32> {
    let mut runner = TestRunner::deterministic();
    (0..count)
        .map(|_| strategy.new_tree(&mut runner).expect("a number").current())
        .collect()
}

#[test]
fn numbers_are_spread_evenly_over_the_range() {
    let all = draws(&numbers(-1.0_f32..3.0), 40_000);
    for quarter in [-1.0_f32, 0.0, 1.0, 2.0] {
        let share = all
            .iter()
            .filter(|x| (quarter..quarter + 1.0).contains(*x))
            .count();
        assert!((9_500..10_500).contains(&share), "{share} from {quarter}");
    }
}

#[test]
fn only_a_closed_range_has_its_end() {
    let end = 1.0_f32;
    let narrow = end.next_down();
    assert!(
        draws(&numbers(narrow..end), 100)
            .iter()
            .all(|x| *x == narrow)
    );
    assert!(draws(&numbers(narrow..=end), 100).contains(&end));
    assert!(draws(&numbers(end..=end), 10).iter().all(|x| *x == end));
}

#[test]
fn a_failure_is_made_as_simple_as_it_gets() {
    let mut runner = TestRunner::deterministic();
    let found = runner.run(&numbers(0.0_f64..100.0), |x| {
        prop_assert!(x < 7.0);
        Ok(())
    });
    let message = format!("{found:?}");
    assert!(message.contains("7.0"), "{message}");
}

#[test]
#[should_panic(expected = "is empty")]
fn a_range_without_numbers_is_a_mistake() {
    let _ = numbers(1.0_f32..1.0);
}

fn rust_files(folder: &Path) -> Vec<PathBuf> {
    fs::read_dir(folder)
        .expect("a folder")
        .map(|entry| entry.expect("an entry").path())
        .flat_map(|path| {
            if path.is_dir() {
                rust_files(&path)
            } else if path.extension().is_some_and(|end| end == "rs") {
                vec![path]
            } else {
                vec![]
            }
        })
        .collect()
}

/// Whether a line has a range of decimal numbers that is neither inside `numbers(…)` nor asked what it contains.
fn draws_from_proptest(line: &str) -> bool {
    line.match_indices("..").any(|(at, _)| {
        let (before, after) = line.split_at(at);
        let start =
            before.trim_end_matches(|c: char| c.is_ascii_alphanumeric() || "._-".contains(c));
        let number = before.trim_start_matches(start);
        let decimal = number.contains('.')
            && number
                .trim_start_matches('-')
                .starts_with(|c: char| c.is_ascii_digit());
        decimal && !start.ends_with("numbers(") && !after.contains(").contains(")
    })
}

#[test]
fn nothing_uses_the_ranges_that_crash() {
    assert!(draws_from_proptest("fn a(x in 0.1_f32..5.0) {"));
    assert!(draws_from_proptest("    (-1.0..=1.0, 0..3)"));
    assert!(!draws_from_proptest(
        "fn a(x in numbers(0.1_f32..5.0), n in 0..9) {"
    ));
    assert!(!draws_from_proptest("(0.0..1.0).contains(&x)"));
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates");
    let found: Vec<String> = rust_files(&crates)
        .into_iter()
        .map(|file| (fs::read_to_string(&file).expect("a text"), file))
        .filter(|(text, _)| text.contains("proptest!"))
        .flat_map(|(text, file)| {
            text.lines()
                .filter(|line| draws_from_proptest(line))
                .map(|line| format!("{}: {}", file.display(), line.trim()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(found.is_empty(), "use `numbers(…)`:\n{}", found.join("\n"));
}
