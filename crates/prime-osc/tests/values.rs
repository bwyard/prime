//! The waves and the envelope for many numbers, next to what they were. The TypeScript package is tested with the same
//! file.

use prime_osc::*;
use reference_values::{Case, cases, check};
use std::collections::BTreeMap;
use std::path::Path;

fn wave(shape: fn(f32) -> f32) -> Vec<Case> {
    cases(24, -1.0, 2.0, |[phase]| vec![shape(phase)])
}

#[test]
fn the_results_are_what_they_were() {
    let now = BTreeMap::from([
        ("lfo_sine", wave(lfo_sine)),
        ("lfo_triangle", wave(lfo_triangle)),
        ("lfo_sawtooth", wave(lfo_sawtooth)),
        ("lfo_cosine", wave(lfo_cosine)),
        (
            "osc_step, 100",
            cases(24, 0.0, 1.0, |[phase, freq]| {
                let (value, next) = osc_step(phase, freq * 40.0, 100.0, lfo_sine);
                vec![value, next]
            }),
        ),
        // Six steps held and four let go.
        (
            "adsr_step, 0.1",
            cases(24, 0.0, 0.5, |[attack, decay, sustain, release]| {
                let params = AdsrParams {
                    attack,
                    decay,
                    sustain,
                    release,
                };
                (0..10)
                    .scan(AdsrState::IDLE, |state, n| {
                        let (value, next) = adsr_step(*state, &params, n < 6, 0.1);
                        *state = next;
                        Some([value, next.elapsed])
                    })
                    .flatten()
                    .collect()
            }),
        ),
    ]);
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/values.json"),
        &now,
    );
}
