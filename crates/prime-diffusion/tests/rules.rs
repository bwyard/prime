//! What holds for every step.

use prime_diffusion::*;
use prime_random::prng_gaussian;
use proptest::prelude::*;
use random_numbers::numbers;

proptest! {
    #[test]
    fn a_step_with_a_seed_is_the_step_with_its_draw(x in numbers(0.0_f32..5.0), mu in numbers(-2.0_f32..2.0), theta in numbers(0.0_f32..2.0), sigma in numbers(0.0_f32..1.0), dt in numbers(0.0_f32..1.0), seed: u32) {
        let (draw, next) = prng_gaussian(seed);
        prop_assert_eq!(ou_step_seeded(x, mu, theta, sigma, dt, seed), (ou_step(x, mu, theta, sigma, dt, draw), next));
        prop_assert_eq!(gbm_step_seeded(x, mu, sigma, dt, seed), (gbm_step(x, mu, sigma, dt, draw), next));
    }

    #[test]
    fn without_chance_it_goes_where_it_is_pulled(x in numbers(0.0_f32..5.0), mu in numbers(-2.0_f32..2.0), theta in numbers(0.0_f32..1.0), dt in numbers(0.0_f32..1.0), w in numbers(-3.0_f32..3.0)) {
        let next = ou_step(x, mu, theta, 0.0, dt, w);
        prop_assert!((next - mu).abs() <= (x - mu).abs() + 1e-5);
        prop_assert!((gbm_step(x, mu, 0.0, dt, w) - x * (mu * dt).exp()).abs() < 1e-3);
        prop_assert!(gbm_step(x, mu, 0.5, dt, w) >= 0.0);
    }
}
