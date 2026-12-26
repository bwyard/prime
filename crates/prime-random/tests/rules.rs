//! What holds for every seed.

#![expect(clippy::float_cmp, reason = "the values are exact")]

use prime_random::*;
use proptest::prelude::*;
use random_numbers::numbers;

/// The seed after `draws` draws: every draw goes on by the same number.
fn after(seed: u32, draws: u32) -> u32 {
    seed.wrapping_add(draws.wrapping_mul(0x6D2B_79F5))
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-3
}

/// The published first results of `SplitMix64` for the seed 1,234,567.
#[test]
fn the_long_draw_is_the_published_one() {
    let published: [u64; 3] = [
        6_457_827_717_110_365_317,
        3_203_168_211_198_807_973,
        9_817_491_932_198_370_423,
    ];
    published.into_iter().fold(1_234_567_u64, |seed, expected| {
        let (value, next) = prng_next_64(seed);
        assert_eq!(value, expected as f64 / 2.0_f64.powi(64));
        next
    });
}

/// Every place of a fine grid is used once before any is used again.
#[test]
fn a_halton_sequence_fills_every_gap() {
    for (base, count) in [(2_u16, 256_u16), (3, 243), (5, 125)] {
        let mut places: Vec<f32> = (0..count)
            .map(|n| van_der_corput(u32::from(n), u32::from(base)) * f32::from(count))
            .collect();
        places.sort_by(f32::total_cmp);
        assert!(
            places
                .iter()
                .zip(0_u16..)
                .all(|(place, n)| close(*place, f32::from(n))),
            "{base}"
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    #[test]
    fn a_draw_moves_the_seed_by_as_many_steps_as_it_takes(seed: u32, entropy: u32) {
        prop_assert_eq!(prng_next(seed).1, after(seed, 1));
        prop_assert_eq!(prng_range_f32(seed, 0.0, 1.0).1, after(seed, 1));
        prop_assert_eq!(prng_range_usize(seed, 9).1, after(seed, 1));
        prop_assert_eq!(prng_bool(seed, 0.5).1, after(seed, 1));
        prop_assert_eq!(prng_exponential(seed, 1.0).1, after(seed, 1));
        prop_assert_eq!(weighted_choice(seed, &[1.0, 2.0]).1, after(seed, 1));
        prop_assert_eq!(prng_next_with_entropy(seed, entropy).1, after(seed, 1) ^ entropy);
        prop_assert_eq!(prng_gaussian(seed).1, after(seed, 2));
        prop_assert_eq!(prng_gaussian_pair(seed).2, after(seed, 2));
        prop_assert_eq!(prng_disk_uniform(seed, 1.0).2, after(seed, 2));
        prop_assert_eq!(prng_annulus_uniform(seed, 1.0, 2.0).2, after(seed, 2));
        prop_assert_eq!(prng_shuffled(seed, &[1, 2, 3, 4]).1, after(seed, 3));
        prop_assert_eq!(monte_carlo_1d(seed, |x| x, 0.0, 1.0, 5).1, after(seed, 5));
        prop_assert_eq!(monte_carlo_2d(seed, |x, _| x, 0.0, 1.0, 0.0, 1.0, 5).1, after(seed, 10));
        prop_assert_eq!(monte_carlo_1d_stratified(seed, |x| x, 0.0, 1.0, 5).1, after(seed, 5));
        prop_assert_eq!(monte_carlo_1d_with_variance(seed, |x| x, 0.0, 1.0, 5).2, after(seed, 5));
    }

    #[test]
    fn a_draw_stays_in_its_range(seed: u32, long_seed: u64, low in numbers(-9.0_f32..9.0), size in numbers(0.01_f32..9.0), n in 1_usize..50) {
        prop_assert!((0.0..1.0).contains(&prng_next(seed).0));
        prop_assert!((low..low + size).contains(&prng_range_f32(seed, low, low + size).0));
        prop_assert!(prng_range_usize(seed, n).0 < n);
        prop_assert!(prng_exponential(seed, size).0 >= 0.0);
        prop_assert!((0.0..1.0).contains(&prng_next_64(long_seed).0));
        let (low, high) = (f64::from(low), f64::from(low + size));
        prop_assert!((low..high).contains(&prng_range_f64(long_seed, low, high).0));
        prop_assert_eq!(prng_range_f64(long_seed, high, low), (high, long_seed));
        prop_assert_eq!(prng_next_64(long_seed).1, long_seed.wrapping_add(0x9E37_79B9_7F4A_7C15));
    }

    #[test]
    fn a_place_in_a_circle_is_inside_it(seed: u32, inner in numbers(0.1_f32..5.0), width in numbers(0.1_f32..5.0)) {
        let (x, y, _) = prng_disk_uniform(seed, inner);
        prop_assert!(x.hypot(y) <= inner + 1e-4);
        let (x, y, _) = prng_annulus_uniform(seed, inner, inner + width);
        prop_assert!((inner - 1e-3..=inner + width + 1e-3).contains(&x.hypot(y)));
    }

    #[test]
    fn a_step_with_its_cause_is_the_same_step(seed: u32) {
        let (step, bell) = (prng_next_causal(seed), prng_gaussian_causal(seed));
        prop_assert_eq!((step.value, step.next_seed, step.parent_seed), (prng_next(seed).0, prng_next(seed).1, seed));
        prop_assert_eq!((bell.value, bell.next_seed, bell.parent_seed), (prng_gaussian(seed).0, prng_gaussian(seed).1, seed));
        prop_assert_eq!(prng_gaussian_pair(seed).0, prng_gaussian(seed).0);
    }

    #[test]
    fn a_shuffle_and_a_choice_keep_what_there_is(seed: u32, items in prop::collection::vec(0_u8..9, 0..20)) {
        let (mut shuffled, _) = prng_shuffled(seed, &items);
        let mut sorted = items.clone();
        shuffled.sort_unstable();
        sorted.sort_unstable();
        prop_assert_eq!(shuffled, sorted);
        let (chosen, _) = prng_choose(seed, &items);
        prop_assert_eq!(chosen.is_none(), items.is_empty());
        prop_assert!(chosen.is_none_or(|item| items.contains(item)));
    }

    #[test]
    fn what_weighs_nothing_is_not_chosen(seed: u32, a in numbers(0.1_f32..5.0), b in numbers(0.1_f32..5.0)) {
        let (choice, _) = weighted_choice(seed, &[a, 0.0, b, 0.0]);
        prop_assert!(choice == 0 || choice == 2, "{choice}");
        // It is the first when the draw falls in the first part.
        let share = prng_next(seed).0 * (a + b);
        prop_assume!((share - a).abs() > 1e-3);
        prop_assert_eq!(choice == 0, share < a);
    }

    #[test]
    fn an_estimate_of_a_simple_area_is_right(seed: u32, a in numbers(-3.0_f32..3.0), size in numbers(0.1_f32..3.0), c in numbers(-3.0_f32..3.0), high in numbers(0.1_f32..3.0)) {
        let (b, d) = (a + size, c + high);
        prop_assert!(close(monte_carlo_1d(seed, |_| 2.0, a, b, 20).0, 2.0 * size));
        prop_assert!(close(monte_carlo_2d(seed, |_, _| 2.0, a, b, c, d, 20).0, 2.0 * size * high));
        let (mean, variance, _) = monte_carlo_1d_with_variance(seed, |_| 2.0, a, b, 20);
        prop_assert!(close(mean, 2.0 * size) && close(variance, 0.0));
        prop_assert_eq!(monte_carlo_1d_with_variance(seed, |x| x, a, b, 1).1, 0.0);
        // One draw in every piece misses a line by at most half a piece.
        let line = (b * b - a * a) / 2.0;
        prop_assert!((monte_carlo_1d_stratified(seed, |x| x, a, b, 50).0 - line).abs() <= size * size / 100.0 + 1e-3);
    }

    #[test]
    fn a_table_of_a_line_is_the_line(a in numbers(-3.0_f32..3.0), size in numbers(0.5_f32..3.0), n in 1_usize..9, x in numbers(-5.0_f32..5.0)) {
        prop_assert!(close(memoize_1d(|x| 2.0 * x - 1.0, a, a + size, n)(x), 2.0 * x - 1.0));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    #[test]
    fn scattered_places_keep_their_distance(seed: u32, width in numbers(2.0_f32..12.0), height in numbers(2.0_f32..12.0), apart in numbers(0.75_f32..3.0)) {
        let (places, _) = poisson_disk_2d(seed, width, height, apart, 20);
        prop_assert!(places.iter().all(|(x, y)| (0.0..width).contains(x) && (0.0..height).contains(y)));
        for (n, (x, y)) in places.iter().enumerate() {
            prop_assert!(places.iter().skip(n + 1).all(|(a, b)| (x - a).hypot(y - b) >= apart - 1e-3));
        }
        prop_assert!(!places.is_empty());
    }
}
