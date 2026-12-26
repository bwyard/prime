//! Whole numbers from those of JavaScript.

/// A whole number from JavaScript, where every number is a float.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "saturates, and callers pass whole numbers that fit"
)]
pub(crate) fn whole(number: f64) -> u32 {
    number as u32
}

/// Like [`whole`], for lengths and counts.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "saturates, and callers pass whole numbers that fit"
)]
pub(crate) fn count(number: f64) -> usize {
    number as usize
}
