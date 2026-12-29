//! The envelope across its stages, and when its gate changes early.

use prime_osc::{
    AdsrParams, AdsrStage, AdsrState, adsr_curve_step, adsr_level, adsr_restart, adsr_step,
};
use proptest::prelude::*;
use random_numbers::numbers;

const DT: f32 = 0.001;
const PARAMS: AdsrParams = AdsrParams {
    attack: 0.1,
    decay: 0.1,
    sustain: 0.7,
    release: 0.5,
};

fn hold(state: AdsrState, gate: bool, steps: usize) -> AdsrState {
    (0..steps).fold(state, |state, _| adsr_step(state, &PARAMS, gate, DT).1)
}

#[test]
fn a_note_during_release_starts_its_attack_from_the_beginning() {
    let fresh = adsr_step(AdsrState::IDLE, &PARAMS, true, DT);
    for released_for in [1, 20, 200, 499] {
        let sustained = hold(AdsrState::IDLE, true, 400);
        let releasing = hold(sustained, false, released_for);
        assert_eq!(releasing.stage, AdsrStage::Release);
        assert_eq!(
            adsr_step(releasing, &PARAMS, true, DT),
            fresh,
            "released for {released_for} steps"
        );
    }
}

#[test]
fn a_note_at_rest_restarts_as_a_new_one() {
    let restarted = adsr_restart(AdsrState::IDLE, &PARAMS, 0.0);
    assert_eq!(
        adsr_step(restarted, &PARAMS, true, DT),
        adsr_step(AdsrState::IDLE, &PARAMS, true, DT)
    );
}

#[test]
fn a_release_that_is_over_restarts_from_silence() {
    let over = AdsrState {
        stage: AdsrStage::Release,
        value: 0.7,
        elapsed: 3.0,
    };
    let restarted = adsr_restart(over, &PARAMS, 5.0);
    assert_eq!((restarted.value, restarted.elapsed), (0.0, 0.0));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4_000))]

    #[test]
    fn its_level_is_the_one_that_is_heard(held in 0_usize..500, released in 0_usize..700, bend in numbers(0.0_f32..8.0)) {
        let run = |state, gate, steps| (0..steps).fold((0.0, state), |(_, state), _| adsr_curve_step(state, &PARAMS, bend, gate, DT));
        let (heard, holding) = run(AdsrState::IDLE, true, held);
        prop_assert!((adsr_level(holding, &PARAMS, bend) - heard).abs() < 1e-6);
        let (_, state) = run(holding, false, released + 1);
        let (next, after) = adsr_curve_step(state, &PARAMS, bend, false, DT);
        // The last step of a release goes to 0 at once.
        let most = if after == AdsrState::IDLE { 0.03 } else { 1e-6 };
        prop_assert!((adsr_level(state, &PARAMS, bend) - next).abs() <= most);
    }

    /// From one step to the next it moves by no more than it does anyway, at every stage.
    #[test]
    fn a_restarted_note_goes_on_from_where_it_is(held in 0_usize..500, released in 0_usize..500, bend in numbers(0.0_f32..8.0)) {
        let run = |state, gate, steps| (0..steps).fold((0.0, state), |(_, state), _| adsr_curve_step(state, &PARAMS, bend, gate, DT));
        let (_, holding) = run(AdsrState::IDLE, true, held);
        let (_, state) = run(holding, false, released);
        // What would be heard next if the note was not started again.
        let gate = state.stage != AdsrStage::Release;
        let (next, _) = adsr_curve_step(state, &PARAMS, bend, gate, DT);
        let restarted = adsr_restart(state, &PARAMS, bend);
        let (level, _) = adsr_curve_step(restarted, &PARAMS, bend, true, DT);
        let most = DT / PARAMS.attack + 8.1 * DT / PARAMS.decay.min(PARAMS.release);
        prop_assert!((level - next).abs() <= most, "{level} after {next}");
        // And from there to the peak at the usual speed.
        let left = ((1.0 - restarted.value) * PARAMS.attack / DT).ceil();
        let steps = (1..=110_u16).find(|&steps| run(restarted, true, usize::from(steps)).1.stage == AdsrStage::Decay);
        prop_assert!(steps.is_some_and(|steps| (f32::from(steps) - left.max(1.0)).abs() <= 1.0), "{steps:?}, not {left}");
    }
}
