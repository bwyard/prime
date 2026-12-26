//! Runs the examples in the main README. It lies outside every crate, so no published one can.

#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
struct ReadmeExamples;
