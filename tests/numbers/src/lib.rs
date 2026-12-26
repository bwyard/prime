//! Random decimal numbers for the tests that try many inputs.
//!
//! The ranges of proptest itself (`0.1..5.0`) crash about once in 60 million draws:
//! <https://github.com/proptest-rs/proptest/issues/683>. Its whole numbers do not, so this draws one of those and puts it
//! in the range. A test in this crate finds every place that uses the other ones.

#![forbid(unsafe_code)]

use proptest::prelude::Strategy;
use std::fmt::Debug;
use std::ops::{Bound, RangeBounds};

/// `f32` or `f64`.
pub trait Number: Copy + Debug + PartialOrd + Into<f64> + 'static {
    /// The nearest number of this type.
    fn nearest(value: f64) -> Self;
    /// The next smaller number.
    #[must_use]
    fn below(self) -> Self;
}

impl Number for f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "rounds to the nearest `f32`"
    )]
    fn nearest(value: f64) -> Self {
        value as Self
    }

    fn below(self) -> Self {
        self.next_down()
    }
}

impl Number for f64 {
    fn nearest(value: f64) -> Self {
        value
    }

    fn below(self) -> Self {
        self.next_down()
    }
}

/// Numbers spread evenly over a range. A failing one is made as small as the start of the range allows.
///
/// # Panics
/// When the range has no start, no end, or nothing in it.
pub fn numbers<T: Number>(range: impl RangeBounds<T>) -> impl Strategy<Value = T> {
    /// As many steps as an `f64` between 0 and 1 can tell apart.
    const STEPS: u64 = 1 << 53;
    let (Bound::Included(&low), Bound::Included(&end) | Bound::Excluded(&end)) =
        (range.start_bound(), range.end_bound())
    else {
        panic!("a range with a start and an end");
    };
    let high = if range.contains(&end) {
        end
    } else {
        end.below()
    };
    assert!(low <= high, "{low:?} to {end:?} is empty");
    let (from, size) = (low.into(), end.into() - low.into());
    (0..=STEPS).prop_map(move |step| {
        let number = T::nearest(from + size * (step as f64 / STEPS as f64));
        // Rounding may go past an end.
        if number > high {
            high
        } else if number < low {
            low
        } else {
            number
        }
    })
}
