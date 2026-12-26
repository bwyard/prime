//! Draws stay in their range, whatever the seed.

use prime_random::{
    prng_bool, prng_choose, prng_exponential, prng_next, prng_range_f32, prng_range_f64,
    prng_range_usize, prng_shuffled,
};

/// Seeds whose draw is so close to 1 that rounding to `f32` used to give exactly 1.
const TOP_SEEDS: [u32; 3] = [52_078_625, 83_753_148, 83_762_413];

#[test]
fn a_draw_is_always_below_one() {
    for seed in TOP_SEEDS {
        let (value, _) = prng_next(seed);
        assert!((0.999_999..1.0).contains(&value), "seed {seed}: {value}");
        assert!(prng_bool(seed, 1.0).0);
        assert!(prng_exponential(seed, 1.0).0.is_finite());
    }
}

#[test]
fn ranges_never_reach_their_upper_end() {
    for seed in TOP_SEEDS {
        for n in [1, 2, 3, 10, 1_000, 16_777_217] {
            assert!(prng_range_usize(seed, n).0 < n, "seed {seed}, n {n}");
        }
        for (min, max) in [(0.0, 1.0), (2.0, 5.0), (-1.0, 1.0), (1_000.0, 1_000.001)] {
            let (value, _) = prng_range_f32(seed, min, max);
            assert!(
                (min..max).contains(&value),
                "seed {seed}: {value} in {min}..{max}"
            );
        }
    }
    assert_eq!(prng_range_usize(1, 0).0, 0);
    for seed in 0..1_000 {
        assert!(prng_range_f64(seed, 1.0, 1.0 + f64::EPSILON).0 < 1.0 + f64::EPSILON);
    }
}

#[test]
fn choosing_and_shuffling_work_for_every_draw() {
    for seed in TOP_SEEDS {
        assert_eq!(prng_choose(seed, &[1, 2, 3]).0, Some(&3));
        assert_eq!(prng_shuffled(seed, &[1, 2, 3]).0.len(), 3);
    }
}
