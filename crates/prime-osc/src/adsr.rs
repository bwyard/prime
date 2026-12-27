//! Envelopes: attack, decay, sustain and release.

use crate::exp_curve;

/// ADSR envelope parameters. All times in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdsrParams {
    /// Attack time (0 → peak in seconds)
    pub attack: f32,
    /// Decay time (peak → sustain in seconds)
    pub decay: f32,
    /// Sustain level [0, 1]
    pub sustain: f32,
    /// Release time (sustain → 0 in seconds)
    pub release: f32,
}

/// ADSR envelope stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdsrStage {
    /// On its way up to the peak.
    Attack,
    /// On its way from the peak down to the sustain level.
    Decay,
    /// Held at the sustain level until the gate goes off.
    Sustain,
    /// Fading out after the gate went off.
    Release,
    /// Silent, until the gate goes on.
    Done,
}

/// ADSR envelope state. Thread forward with each call to `adsr_step`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdsrState {
    /// Current envelope stage.
    pub stage: AdsrStage,
    /// Level in [0, 1] of the last step. In the release it stays the level where that began. [`adsr_level`] gives
    /// the level at every stage.
    pub value: f32,
    /// Time elapsed in the current stage (seconds).
    pub elapsed: f32,
}

impl AdsrState {
    /// Initial state — envelope at rest (gate off).
    pub const IDLE: Self = Self {
        stage: AdsrStage::Done,
        value: 0.0,
        elapsed: 0.0,
    };
}

/// Advance ADSR envelope by one time step — pure LOAD + COMPUTE.
///
/// # Math
///   Attack:  value += dt / attack
///   Decay:   value = lerp(1, sustain, elapsed / decay)
///   Sustain: value = sustain
///   Release: value = sustain_at_release × (1 − elapsed / release)
///   Done:    value = 0
///
/// # Arguments
/// * `state` - Current envelope state.
/// * `params` - ADSR parameters.
/// * `gate` - true = note on, false = note off (trigger release).
/// * `dt` - Delta time in seconds.
///
/// # Returns
/// `(value, new_state)` — thread `new_state` forward.
///
/// # Edge cases
/// * Gate goes false mid-attack → transitions immediately to release.
/// * Gate goes true mid-release → attack restarts from 0, which can click. [`adsr_restart`] goes on from the level it has.
/// * Zero attack time → jumps directly to decay in one step.
///
/// # Example
/// ```rust
/// use prime_osc::{AdsrState, AdsrParams, adsr_step};
/// let params = AdsrParams { attack: 0.1, decay: 0.1, sustain: 0.7, release: 0.2 };
/// let (v, s1) = adsr_step(AdsrState::IDLE, &params, true, 0.016);
/// assert!(v > 0.0);
/// ```
#[must_use]
pub fn adsr_step(state: AdsrState, params: &AdsrParams, gate: bool, dt: f32) -> (f32, AdsrState) {
    adsr_curve_step(state, params, 0.0, gate, dt)
}

/// [`adsr_step`] with a decay and release that fall fast at first and then level out.
///
/// # Math
///   Decay:   value = lerp(1, sustain, curve(elapsed / decay))
///   Release: value = sustain_at_release × (1 − curve(elapsed / release))
///
/// where `curve` is [`exp_curve`] with this `bend`. Attack and all times are those of [`adsr_step`].
///
/// # Arguments
/// * `bend` - 0 gives [`adsr_step`]. Struck and plucked sounds are around 5.
///
/// # Returns
/// `(value, new_state)` — thread `new_state` forward.
///
/// # Example
/// ```rust
/// use prime_osc::{adsr_curve_step, AdsrParams, AdsrState};
/// let params = AdsrParams { attack: 0.0, decay: 0.1, sustain: 0.0, release: 0.1 };
/// let halfway = (0..51).fold((0.0, AdsrState::IDLE), |(_, s), _| adsr_curve_step(s, &params, 5.0, true, 0.001));
/// assert!((halfway.0 - 0.076).abs() < 1e-3);
/// ```
#[must_use]
pub fn adsr_curve_step(
    state: AdsrState,
    params: &AdsrParams,
    bend: f32,
    gate: bool,
    dt: f32,
) -> (f32, AdsrState) {
    let attack = params.attack.max(1e-4);
    let decay = params.decay.max(1e-4);
    let release = params.release.max(1e-4);
    let sustain = params.sustain.clamp(0.0, 1.0);

    let at = |stage, value, elapsed| {
        let state = AdsrState {
            stage,
            value,
            elapsed,
        };
        (value, state)
    };

    match (state.stage, gate) {
        // Gate off → begin or continue release from current level
        (AdsrStage::Done, false) => (0.0, AdsrState::IDLE),

        (_, false) if state.stage != AdsrStage::Release && state.stage != AdsrStage::Done => {
            // Transition into release — preserve current value as start point
            let new_state = AdsrState {
                stage: AdsrStage::Release,
                value: state.value,
                elapsed: 0.0,
            };
            (state.value, new_state)
        }

        (AdsrStage::Release, false) => {
            let t = (state.elapsed / release).min(1.0);
            let new_val = state.value * (1.0 - exp_curve(t, bend));
            let new_elapsed = state.elapsed + dt;
            if new_elapsed >= release {
                (0.0, AdsrState::IDLE)
            } else {
                (
                    new_val,
                    AdsrState {
                        stage: AdsrStage::Release,
                        value: state.value,
                        elapsed: new_elapsed,
                    },
                )
            }
        }

        // Gate on
        (AdsrStage::Done | AdsrStage::Release, true) => {
            // (Re-)trigger: restart from attack. `state.elapsed` still holds the release time.
            let new_elapsed = dt;
            let new_val = (new_elapsed / attack).min(1.0);
            if new_elapsed >= attack {
                at(AdsrStage::Decay, 1.0, 0.0)
            } else {
                at(AdsrStage::Attack, new_val, new_elapsed)
            }
        }

        (AdsrStage::Attack, true) => {
            let new_elapsed = state.elapsed + dt;
            let new_val = (new_elapsed / attack).min(1.0);
            if new_elapsed >= attack {
                at(AdsrStage::Decay, 1.0, 0.0)
            } else {
                at(AdsrStage::Attack, new_val, new_elapsed)
            }
        }

        (AdsrStage::Decay, true) => {
            let new_elapsed = state.elapsed + dt;
            let t = (new_elapsed / decay).min(1.0);
            let new_val = 1.0 + (sustain - 1.0) * exp_curve(t, bend);
            if new_elapsed >= decay {
                at(AdsrStage::Sustain, sustain, 0.0)
            } else {
                at(AdsrStage::Decay, new_val, new_elapsed)
            }
        }

        (AdsrStage::Sustain, true) => (
            sustain,
            AdsrState {
                stage: AdsrStage::Sustain,
                value: sustain,
                elapsed: state.elapsed + dt,
            },
        ),

        // Catch-all (shouldn't be reachable)
        _ => (0.0, AdsrState::IDLE),
    }
}

/// How loud an envelope is, from its state alone.
///
/// `state.value` is that too, except in the release, where it stays at the level where the release began.
///
/// # Math
///   level = value × (1 − curve(elapsed / release)) in the release, and value in every other stage
///
/// # Arguments
/// * `state` - State of a note at any stage
/// * `params` - The parameters the envelope runs with
/// * `bend` - The one given to [`adsr_curve_step`], or 0 with [`adsr_step`]
///
/// # Returns
/// The level that the last step gave. In the release, the one that the next step gives.
///
/// # Example
/// ```rust
/// use prime_osc::{adsr_level, AdsrParams, AdsrStage, AdsrState};
/// let params = AdsrParams { attack: 0.1, decay: 0.1, sustain: 0.7, release: 0.2 };
/// // Halfway through the release, half is left of 0.7.
/// let fading = AdsrState { stage: AdsrStage::Release, value: 0.7, elapsed: 0.1 };
/// assert!((adsr_level(fading, &params, 0.0) - 0.35).abs() < 1e-6);
/// ```
#[must_use]
pub fn adsr_level(state: AdsrState, params: &AdsrParams, bend: f32) -> f32 {
    let left = if state.stage == AdsrStage::Release {
        1.0 - exp_curve(state.elapsed / params.release.max(1e-4), bend)
    } else {
        1.0
    };
    (state.value * left).clamp(0.0, 1.0)
}

/// Starts a note again from the level its envelope has now, so that it does not click.
///
/// Give the state that comes back to the next step, with the gate on. It goes to the peak at its usual speed, so from
/// halfway up it takes half the attack.
///
/// # Math
///   level = the one of [`adsr_level`]
///   new state: attack, with elapsed = level × attack
///
/// # Arguments
/// * `state` - State of a note at any stage. One at rest gives the start of a new note
/// * `params` - The parameters the envelope runs with
/// * `bend` - The one given to [`adsr_curve_step`], or 0 with [`adsr_step`]
///
/// # Example
/// ```rust
/// use prime_osc::{adsr_restart, adsr_step, AdsrParams, AdsrStage, AdsrState};
/// let params = AdsrParams { attack: 0.1, decay: 0.1, sustain: 0.7, release: 0.2 };
/// // Halfway through the release, 0.35 is left of 0.7.
/// let fading = AdsrState { stage: AdsrStage::Release, value: 0.7, elapsed: 0.1 };
/// let (level, _) = adsr_step(adsr_restart(fading, &params, 0.0), &params, true, 0.001);
/// assert!((level - 0.36).abs() < 1e-6);
/// ```
#[must_use]
pub fn adsr_restart(state: AdsrState, params: &AdsrParams, bend: f32) -> AdsrState {
    let level = adsr_level(state, params, bend);
    AdsrState {
        stage: AdsrStage::Attack,
        value: level,
        elapsed: level * params.attack.max(1e-4),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::EPS;

    // adsr_step
    #[test]
    fn adsr_starts_at_zero() {
        let params = AdsrParams {
            attack: 0.1,
            decay: 0.1,
            sustain: 0.7,
            release: 0.2,
        };
        let (v, _) = adsr_step(AdsrState::IDLE, &params, false, 0.016);
        assert!((v).abs() < EPS);
    }

    #[test]
    fn adsr_gate_on_rises() {
        let params = AdsrParams {
            attack: 0.1,
            decay: 0.1,
            sustain: 0.7,
            release: 0.2,
        };
        let (v, _) = adsr_step(AdsrState::IDLE, &params, true, 0.016);
        assert!(v > 0.0);
    }

    #[test]
    fn adsr_reaches_sustain() {
        let params = AdsrParams {
            attack: 0.01,
            decay: 0.01,
            sustain: 0.7,
            release: 0.2,
        };
        let final_state = (0..500).fold((0.0_f32, AdsrState::IDLE), |(_, s), _| {
            adsr_step(s, &params, true, 0.016)
        });
        assert!((final_state.0 - 0.7).abs() < 0.01);
    }

    #[test]
    fn adsr_release_decays_to_zero() {
        let params = AdsrParams {
            attack: 0.01,
            decay: 0.01,
            sustain: 0.7,
            release: 0.1,
        };
        // Reach sustain first
        let (_, sustain_state) = (0..200).fold((0.0_f32, AdsrState::IDLE), |(_, s), _| {
            adsr_step(s, &params, true, 0.016)
        });
        // Then release
        let (v, _) = (0..500).fold((0.0_f32, sustain_state), |(_, s), _| {
            adsr_step(s, &params, false, 0.016)
        });
        assert!(v.abs() < 0.01);
    }
}
