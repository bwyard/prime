//! The bindings give what the crates give, with every argument and every result in its place.

use prime_osc::{AdsrParams, AdsrStage, AdsrState};
use prime_signal::SvfState;

fn pair((a, b): (f32, f32)) -> [f32; 2] {
    [a, b]
}

#[test]
fn the_waves_and_curves_are_those_of_the_crate() {
    for phase in [0.0, 0.2, 0.49, 0.74, 0.97] {
        assert_eq!(
            *prime_wasm::saw_step(phase, 3_000.0, 48_000.0),
            pair(prime_osc::saw_step(phase, 3_000.0, 48_000.0))
        );
        assert_eq!(
            *prime_wasm::pulse_step(phase, 3_000.0, 48_000.0, 0.3),
            pair(prime_osc::pulse_step(phase, 3_000.0, 48_000.0, 0.3))
        );
        assert_eq!(
            *prime_wasm::triangle_step(phase, 3_000.0, 48_000.0),
            pair(prime_osc::triangle_step(phase, 3_000.0, 48_000.0))
        );
        assert_eq!(
            prime_wasm::exp_curve(phase, 5.0),
            prime_osc::exp_curve(phase, 5.0)
        );
        assert_eq!(
            prime_wasm::glide(110.0, 440.0, phase),
            prime_osc::glide(110.0, 440.0, phase)
        );
    }
}

#[test]
fn an_envelope_goes_through_every_stage_like_that_of_the_crate() {
    let params = AdsrParams {
        attack: 0.02,
        decay: 0.05,
        sustain: 0.4,
        release: 0.03,
    };
    let number = |stage| match stage {
        AdsrStage::Done => 0_u8,
        AdsrStage::Attack => 1,
        AdsrStage::Decay => 2,
        AdsrStage::Sustain => 3,
        AdsrStage::Release => 4,
    };
    let (_, stages) = (0..160_u8).fold((AdsrState::IDLE, Vec::new()), |(state, stages), n| {
        let (gate, bend) = (n < 100, 5.0);
        let stage = number(state.stage);
        let (value, next) = prime_osc::adsr_curve_step(state, &params, bend, gate, 0.001);
        let expected = |value: f32, next: AdsrState| {
            [
                value,
                f32::from(number(next.stage)),
                next.value,
                next.elapsed,
            ]
        };
        assert_eq!(
            *prime_wasm::adsr_curve_step(
                stage.into(),
                state.value,
                state.elapsed,
                0.02,
                0.05,
                0.4,
                0.03,
                bend,
                gate,
                0.001
            ),
            expected(value, next)
        );
        let (plain, plain_next) = prime_osc::adsr_step(state, &params, gate, 0.001);
        assert_eq!(
            *prime_wasm::adsr_step(
                stage.into(),
                state.value,
                state.elapsed,
                0.02,
                0.05,
                0.4,
                0.03,
                gate,
                0.001
            ),
            expected(plain, plain_next)
        );
        (next, [stages, vec![stage]].concat())
    });
    let seen = |stage| stages.contains(&stage);
    assert!((0..=4).all(seen), "{stages:?}");
}

#[test]
fn the_filter_gives_its_outputs_and_then_its_state() {
    let state = SvfState {
        band: 0.2,
        low: -0.4,
    };
    let (out, next) = prime_signal::svf_step(state, 0.7, 500.0, 3.0, 48_000.0);
    assert_eq!(
        *prime_wasm::svf_step(0.2, -0.4, 0.7, 500.0, 3.0, 48_000.0),
        [out.low, out.band, out.high, next.band, next.low]
    );
}

#[test]
fn time_is_counted_with_64_bits() {
    let beats = -7.3;
    assert_eq!(
        prime_wasm::beats_to_seconds(beats, 174.0),
        prime_tempo::beats_to_seconds(beats, 174.0)
    );
    assert_eq!(
        prime_wasm::seconds_to_beats(beats, 174.0),
        prime_tempo::seconds_to_beats(beats, 174.0)
    );
    assert_eq!(
        prime_wasm::samples_per_beat(174.0, 44_100.0),
        prime_tempo::samples_per_beat(174.0, 44_100.0)
    );
    assert_eq!(
        prime_wasm::beats_to_samples(beats, 174.0, 44_100.0),
        prime_tempo::beats_to_samples(beats, 174.0, 44_100.0)
    );
    assert_eq!(
        prime_wasm::samples_to_beats(beats, 174.0, 44_100.0),
        prime_tempo::samples_to_beats(beats, 174.0, 44_100.0)
    );
    assert_eq!(
        prime_wasm::beats_to_ticks(beats, 96.0),
        prime_tempo::beats_to_ticks(beats, 96.0)
    );
    assert_eq!(
        prime_wasm::beats_to_nearest_tick(beats, 96.0),
        prime_tempo::beats_to_nearest_tick(beats, 96.0)
    );
    assert_eq!(
        prime_wasm::ticks_to_beats(beats, 96.0),
        prime_tempo::ticks_to_beats(beats, 96.0)
    );
    assert_eq!(*prime_wasm::bar_and_beat(-1.0, 3.5), [-1.0, 2.5]);
    assert_eq!(*prime_wasm::bar_and_beat(-1e-20, 4.0), [0.0, 0.0]);
    assert_eq!(prime_wasm::beats_at(-1.0, 3.0, 3.5), -0.5);
}

#[test]
fn the_rhythm_is_that_of_the_crate() {
    for step in -12..12_i32 {
        let position = f64::from(step) * 0.7;
        assert_eq!(
            prime_wasm::euclidean_hit(step.into(), 5.0, 8.0, 1.0),
            prime_tempo::euclidean_hit(step.into(), 5.0, 8.0, 1.0)
        );
        assert_eq!(
            prime_wasm::rotate_step(step.into(), 7.0, 3.0),
            prime_tempo::rotate_step(step.into(), 7.0, 3.0)
        );
        let (repeat, place) = prime_tempo::ratchet(position, 3.0);
        assert_eq!(*prime_wasm::ratchet(position, 3.0), [repeat, place]);
        assert_eq!(
            prime_wasm::ratchet_position(step.into(), 2.0, 3.0),
            prime_tempo::ratchet_position(step.into(), 2.0, 3.0)
        );
        assert_eq!(
            prime_wasm::swing(position, 0.6),
            prime_tempo::swing(position, 0.6)
        );
        assert_eq!(
            prime_wasm::unswing(position, 0.6),
            prime_tempo::unswing(position, 0.6)
        );
        assert_eq!(
            prime_wasm::loop_position(position, 1.5, 2.5),
            prime_tempo::loop_position(position, 1.5, 2.5)
        );
    }
}
