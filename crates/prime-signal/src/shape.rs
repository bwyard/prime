//! Bending a sound, sample by sample.

use std::f32::consts::FRAC_PI_2;

/// Wave folder: what goes above 1 comes back down, and up again further on. Turn the input up for more overtones.
///
/// It folds along a sine, and takes the mean over the way from the last sample to this one, which keeps most false
/// tones out. That delays the sound by half a sample and softens the highest tones a little.
///
/// Pitch times level sets how far it can be driven: up to a third of the sample rate, false tones stay 50 dB below the
/// loudest overtone. At 48 kHz that is a level of 16 at 1 kHz, and 4 at 4 kHz. Further up they soon get loud.
///
/// # Math
///   m = (previous + input) / 2,  w = π/4 × (input − previous)
///   y = sin(π/2 × m) × sin(w) / w
///
/// which is the mean of sin(π/2 × x) between the two samples.
///
/// # Arguments
/// * `previous` - The input of the call before, 0 at the start
/// * `input` - 1 gets to the first fold, 3 to the second, 5 to the third
///
/// # Returns
/// A value in [-1, 1]. Keep `input` for the next call.
///
/// # Example
/// ```rust
/// assert!((prime_signal::fold_step(1.0, 1.0) - 1.0).abs() < 1e-6);
/// assert!(prime_signal::fold_step(2.0, 2.0).abs() < 1e-6);
/// ```
#[must_use]
pub fn fold_step(previous: f32, input: f32) -> f32 {
    let way = FRAC_PI_2 * 0.5 * (input - previous);
    let mean = if way.abs() < 0.01 {
        1.0 - way * way / 6.0
    } else {
        way.sin() / way
    };
    (FRAC_PI_2 * f32::midpoint(previous, input)).sin() * mean
}

/// Soft limiter: leaves everything up to `knee` as it is and bends what is louder, so that nothing gets above 1.
///
/// It has no memory. Loud sounds get overtones, as from a warm amplifier, and high ones false tones too. With a knee of
/// 0.8 those stay 40 dB below the sound while pitch times level is at most a sixth of the sample rate: at 48 kHz a level
/// of 8 at 1 kHz, and 2 at 4 kHz. A lower knee bends more gently and makes fewer.
///
/// # Math
///   y = x,  if |x| ≤ knee
///   y = sign(x) × (knee + (1 − knee) × tanh((|x| − knee) / (1 − knee))),  otherwise
///
/// The slope is 1 on both sides of the knee, so there is no corner.
///
/// # Edge cases
/// * `knee` is clamped to [0, 1]; with 1 everything above is cut off, with 0 all of it is bent
///
/// # Example
/// ```rust
/// use prime_signal::soft_limit;
/// assert_eq!(soft_limit(0.5, 0.8), 0.5);
/// assert!(soft_limit(1.0, 0.8) > 0.9 && soft_limit(100.0, 0.8) <= 1.0);
/// ```
#[must_use]
pub fn soft_limit(x: f32, knee: f32) -> f32 {
    let knee = knee.clamp(0.0, 1.0);
    let level = x.abs();
    if level <= knee {
        return x;
    }
    let room = 1.0 - knee;
    if room <= 0.0 {
        return 1.0_f32.copysign(x);
    }
    (knee + room * ((level - knee) / room).tanh())
        .min(1.0)
        .copysign(x)
}
