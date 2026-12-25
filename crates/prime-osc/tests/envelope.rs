//! The envelope across its stages, and when its gate changes early.

use prime_osc::{AdsrParams, AdsrStage, AdsrState, adsr_step};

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
