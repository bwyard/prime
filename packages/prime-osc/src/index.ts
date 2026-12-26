/**
 * prime-osc — Oscillators and envelopes.
 *
 * All public functions are LOAD + COMPUTE. No STORE. No JUMP.
 * Phase threads forward as an explicit value — same inputs → same output.
 *
 * Rust counts with 32 bits here and TypeScript with 64. For the same input a result differs from the one in Rust by at
 * most 1e-4, or by 1e-4 of its size when it is larger than 1. Two things differ more:
 * - A saw or pulse below about 50 Hz (at 48 kHz) within two samples of its jump: up to 2e-4 at 20 Hz.
 * - A phase that is passed on for many samples, because Rust rounds it every time: at 440 Hz and 48 kHz it is 0.003 of a
 *   turn apart after ten seconds.
 */

// ── LFO shape functions ──────────────────────────────────────────────────────

/**
 * Sine wave at normalised phase.
 *
 * @param phase - Normalised phase in [0, 1). Wraps automatically.
 * @returns Value in [-1, 1].
 *
 * @example
 * lfoSine(0.25) // ≈ 1.0 — quarter cycle
 */
export const lfoSine = (phase: number): number =>
  Math.sin(phase * Math.PI * 2)

/**
 * Triangle wave at normalised phase.
 *
 * @remarks
 *   p = frac(phase),  y = 2 × |2p − 1| − 1
 *
 * @param phase - Normalised phase in [0, 1).
 * @returns Value in [-1, 1]. Peaks at phase=0.25, troughs at phase=0.75.
 *
 * @example
 * lfoTriangle(0.25) // 1.0 — peak
 */
export const lfoTriangle = (phase: number): number => {
  const p = (phase + 0.75) - Math.floor(phase + 0.75)
  return 2 * Math.abs(2 * p - 1) - 1
}

/**
 * Sawtooth wave (rising) at normalised phase.
 *
 * @remarks
 *   y = 2 × frac(phase) − 1
 *
 * @param phase - Normalised phase in [0, 1).
 * @returns Value in [-1, 1).
 *
 * @example
 * lfoSawtooth(0.0) // -1.0 — start of cycle
 */
export const lfoSawtooth = (phase: number): number => {
  const p = phase - Math.floor(phase)
  return 2 * p - 1
}

/**
 * Cosine wave at normalised phase.
 *
 * @remarks y = cos(phase x 2pi)
 * @param phase - Normalised phase in [0, 1). Wraps automatically.
 * @returns Value in [-1, 1].
 *
 * @example
 * lfoCosine(0.0) // 1.0
 * lfoCosine(0.5) // -1.0
 */
export const lfoCosine = (phase: number): number =>
  Math.cos(phase * Math.PI * 2)

/**
 * Square wave at normalised phase.
 *
 * @remarks
 *   y = +1 if frac(phase) < width, else -1
 *
 * @param phase - Normalised phase in [0, 1).
 * @param width - Duty cycle in (0, 1). Default 0.5.
 * @returns Value in {-1, +1}.
 *
 * @example
 * lfoSquare(0.1, 0.5) // 1.0 — first half of cycle
 */
export const lfoSquare = (phase: number, width = 0.5): number => {
  const p = phase - Math.floor(phase)
  const w = Math.min(0.999, Math.max(0.001, width))
  return p < w ? 1 : -1
}

// ── Oscillator step ──────────────────────────────────────────────────────────

/**
 * Advance oscillator phase by one sample — APPEND pattern.
 *
 * @remarks
 *   new_phase = frac(phase + freq / sampleRate)
 *   y = shape(new_phase)
 *
 * @param phase - Current phase in [0, 1).
 * @param freq - Frequency in Hz.
 * @param sampleRate - Sample rate in Hz.
 * @param shape - Shape function: lfoSine, lfoTriangle, etc.
 * @returns `[sample, newPhase]` — thread `newPhase` into the next call.
 *
 * @example
 * const [y, p1] = oscStep(0, 440, 44100, lfoSine)
 * const [y2, p2] = oscStep(p1, 440, 44100, lfoSine)
 */
export const oscStep = (
  phase: number,
  freq: number,
  sampleRate: number,
  shape: (phase: number) => number,
): [number, number] => {
  const sr = Math.max(sampleRate, 1)
  const newPhase = (phase + freq / sr) % 1
  return [shape(newPhase), newPhase]
}

// ── Band-limited waves ───────────────────────────────────────────────────────

/** The part of a phase after the point, with the sign of the phase. */
const turn = (x: number): number => x - Math.trunc(x)

/** The distance from the whole number below, never less than 0. */
const turnForward = (x: number): number => x - Math.floor(x)

const phaseStep = (freq: number, sampleRate: number): number =>
  Math.min(0.5, Math.max(0, freq / Math.max(sampleRate, 1)))

/** Distance from the smoothed jump to the sharp one, `t` samples away from it. */
const blepResidual = (t: number): number => {
  if (t >= 2) return 0
  if (t >= 1) return (2 - t) ** 4 / 12
  return 1 - t * (4 / 3 - t * t * (2 / 3 - t / 4))
}

/** Correction that rounds off an upward jump of height 2 at phase 0. */
const polyBlep = (phase: number, step: number): number =>
  step <= 0 ? 0 : blepResidual((1 - phase) / step) - blepResidual(phase / step)

/** Distance from the smoothed corner to the sharp one: the integral of {@link blepResidual} from `t` to 2. */
const blampResidual = (t: number): number => {
  if (t >= 2) return 0
  if (t >= 1) return (2 - t) ** 5 / 60
  return 7 / 15 - t * (1 - t * (2 / 3 - t * t * (1 / 6 - t / 20)))
}

/** Correction that rounds off a corner at phase 0 whose slope rises by 2 per sample. */
const polyBlamp = (phase: number, step: number): number =>
  step <= 0 ? 0 : blampResidual((1 - phase) / step) + blampResidual(phase / step)

/**
 * Sawtooth for audio rates: like {@link oscStep} with {@link lfoSawtooth}, with far less aliasing.
 *
 * @remarks
 *   d = freq / sampleRate
 *   newPhase = frac(phase + d)
 *   y = 2 × newPhase − 1 − blep(newPhase, d)
 *
 * where `blep` replaces the jump with a smooth curve, two samples wide on each side.
 * The curve also softens the top end: about 2.5 dB at 10 kHz with a 48 kHz sample rate.
 *
 * @param phase - Current phase in [0, 1).
 * @param freq - Frequency in Hz. Below 0 counts as 0, above half the sample rate as half.
 * @param sampleRate - Sample rate in Hz.
 * @returns `[sample, newPhase]` — thread `newPhase` into the next call.
 *
 * @example
 * sawStep(0.25, 480, 48_000) // ≈ [-0.48, 0.26]
 */
export const sawStep = (phase: number, freq: number, sampleRate: number): [number, number] => {
  const step = phaseStep(freq, sampleRate)
  const newPhase = turn(phase + step)
  return [2 * newPhase - 1 - polyBlep(newPhase, step), newPhase]
}

/**
 * Pulse wave for audio rates: like {@link oscStep} with {@link lfoSquare}, with far less aliasing.
 *
 * @remarks
 *   d = freq / sampleRate
 *   newPhase = frac(phase + d)
 *   y = square(newPhase, width) + blep(newPhase, d) − blep(frac(newPhase − width), d)
 *
 * @param phase - Current phase in [0, 1).
 * @param freq - Frequency in Hz. Below 0 counts as 0, above half the sample rate as half.
 * @param sampleRate - Sample rate in Hz.
 * @param width - Share of the cycle that is high, clamped to [0.001, 0.999]. 0.5 is a square wave.
 * @returns `[sample, newPhase]` — thread `newPhase` into the next call.
 *
 * @example
 * pulseStep(0.25, 480, 48_000, 0.5) // ≈ [1, 0.26]
 */
export const pulseStep = (phase: number, freq: number, sampleRate: number, width: number): [number, number] => {
  const step = phaseStep(freq, sampleRate)
  const newPhase = turn(phase + step)
  const sinceFall = turnForward(newPhase - Math.min(0.999, Math.max(0.001, width)))
  return [lfoSquare(newPhase, width) + polyBlep(newPhase, step) - polyBlep(sinceFall, step), newPhase]
}

/**
 * Triangle for audio rates: like {@link oscStep} with {@link lfoTriangle}, with far less aliasing.
 *
 * @remarks
 *   d = freq / sampleRate
 *   newPhase = frac(phase + d)
 *   y = triangle(newPhase) + 4d × (blamp(frac(newPhase − 0.75), d) − blamp(frac(newPhase − 0.25), d))
 *
 * where `blamp` replaces each corner with a smooth curve, two samples wide on each side.
 *
 * @param phase - Current phase in [0, 1).
 * @param freq - Frequency in Hz. Below 0 counts as 0, above half the sample rate as half.
 * @param sampleRate - Sample rate in Hz.
 * @returns `[sample, newPhase]` — thread `newPhase` into the next call.
 *
 * @example
 * triangleStep(0.115, 480, 48_000) // ≈ [0.5, 0.125]
 */
export const triangleStep = (phase: number, freq: number, sampleRate: number): [number, number] => {
  const step = phaseStep(freq, sampleRate)
  const newPhase = turn(phase + step)
  const rounding = polyBlamp(turnForward(newPhase - 0.75), step) - polyBlamp(turnForward(newPhase - 0.25), step)
  return [lfoTriangle(newPhase) + 4 * step * rounding, newPhase]
}

// ── Curves ───────────────────────────────────────────────────────────────────

const share = (t: number): number => Math.min(1, Math.max(0, t))

/**
 * How far an exponential approach has come at `t`, scaled to arrive exactly at `t = 1`.
 *
 * @remarks
 *   y = (1 − e^(−bend × t)) / (1 − e^(−bend))
 *   bend = 0 → y = t
 *
 * @param t - Time as a share of the whole, clamped to [0, 1].
 * @param bend - 0 is a straight line. At 7 half the way is done after a tenth of the time. Below 0 counts as 0.
 * @returns Share of the way in [0, 1].
 *
 * @example
 * expCurve(0.5, 0) // 0.5
 * expCurve(0.1, 7) // ≈ 0.504
 */
export const expCurve = (t: number, bend: number): number =>
  bend > 0 ? Math.expm1(-bend * share(t)) / Math.expm1(-bend) : share(t)

/**
 * Pitch on the way from one frequency to another, by equal intervals in equal times.
 *
 * @remarks
 *   y = from × (to / from)^t
 *
 * @param from - Frequency at the start. Below 0.001 counts as 0.001, because no interval leads to 0.
 * @param to - Frequency at the end, with the same limit.
 * @param t - Share of the way, clamped to [0, 1].
 * @returns Frequency at `t`.
 *
 * @example
 * glide(110, 440, 0.5) // ≈ 220
 */
export const glide = (from: number, to: number, t: number): number => {
  const [start, end] = [Math.max(from, 1e-3), Math.max(to, 1e-3)]
  return start * (end / start) ** share(t)
}

// ── ADSR envelope ────────────────────────────────────────────────────────────

/** ADSR stage identifier. */
export type AdsrStage = 'attack' | 'decay' | 'sustain' | 'release' | 'done'

/** ADSR envelope parameters. All times in seconds. */
export type AdsrParams = {
  /** Attack time: 0 → 1 */
  readonly attack: number
  /** Decay time: 1 → sustain */
  readonly decay: number
  /** Sustain level [0, 1] */
  readonly sustain: number
  /** Release time: sustain → 0 */
  readonly release: number
}

/** ADSR envelope state. Thread this forward with each call to adsrStep. */
export type AdsrState = {
  readonly stage: AdsrStage
  /** Current envelope value in [0, 1]. */
  readonly value: number
  /** Time elapsed in current stage (seconds). */
  readonly elapsed: number
}

/** Initial envelope state — at rest. */
export const ADSR_IDLE: AdsrState = { stage: 'done', value: 0, elapsed: 0 }

/**
 * Advance ADSR envelope by one time step — pure LOAD + COMPUTE.
 *
 * @remarks
 *   Attack:  value rises 0 → 1 over attack seconds
 *   Decay:   value falls 1 → sustain over decay seconds
 *   Sustain: value holds at sustain while gate is on
 *   Release: value falls from current → 0 over release seconds
 *   Done:    value = 0
 *
 * @param state - Current envelope state.
 * @param params - ADSR parameters.
 * @param gate - true = note on, false = note off (trigger release).
 * @param dt - Delta time in seconds.
 * @returns `[value, newState]` — thread `newState` forward.
 *
 * @example
 * const params = { attack: 0.1, decay: 0.1, sustain: 0.7, release: 0.2 }
 * const [v, s1] = adsrStep(ADSR_IDLE, params, true, 0.016)
 */
export const adsrStep = (
  state: AdsrState,
  params: AdsrParams,
  gate: boolean,
  dt: number,
): [number, AdsrState] => adsrCurveStep(state, params, 0, gate, dt)

/**
 * {@link adsrStep} with a decay and release that fall fast at first and then level out.
 *
 * @remarks
 *   Decay:   value = lerp(1, sustain, curve(elapsed / decay))
 *   Release: value = sustainAtRelease × (1 − curve(elapsed / release))
 *
 * where `curve` is {@link expCurve} with this `bend`. Attack and all times are those of {@link adsrStep}.
 *
 * @param state - Current envelope state.
 * @param params - ADSR parameters.
 * @param bend - 0 gives {@link adsrStep}. Struck and plucked sounds are around 5.
 * @param gate - true = note on, false = note off (trigger release).
 * @param dt - Delta time in seconds.
 * @returns `[value, newState]` — thread `newState` forward.
 *
 * @example
 * const params = { attack: 0, decay: 0.1, sustain: 0, release: 0.1 }
 * const [value] = Array.from({ length: 51 }).reduce<[number, AdsrState]>(
 *   ([, state]) => adsrCurveStep(state, params, 5, true, 0.001),
 *   [0, ADSR_IDLE],
 * )
 * // value ≈ 0.076, halfway through the decay
 */
export const adsrCurveStep = (
  state: AdsrState,
  params: AdsrParams,
  bend: number,
  gate: boolean,
  dt: number,
): [number, AdsrState] => {
  const attack = Math.max(params.attack, 1e-4)
  const decay = Math.max(params.decay, 1e-4)
  const release = Math.max(params.release, 1e-4)
  const sustain = Math.min(1, Math.max(0, params.sustain))

  if (!gate) {
    if (state.stage === 'done') return [0, ADSR_IDLE]
    if (state.stage === 'release') {
      const t = Math.min(1, state.elapsed / release)
      const newElapsed = state.elapsed + dt
      if (newElapsed >= release) return [0, ADSR_IDLE]
      return [state.value * (1 - expCurve(t, bend)), { stage: 'release', value: state.value, elapsed: newElapsed }]
    }
    return [state.value, { stage: 'release', value: state.value, elapsed: 0 }]
  }

  if (state.stage === 'done' || state.stage === 'release') {
    const newElapsed = dt
    const newVal = Math.min(1, newElapsed / attack)
    if (newElapsed >= attack) return [1, { stage: 'decay', value: 1, elapsed: 0 }]
    return [newVal, { stage: 'attack', value: newVal, elapsed: newElapsed }]
  }

  if (state.stage === 'attack') {
    const newElapsed = state.elapsed + dt
    const newVal = Math.min(1, newElapsed / attack)
    if (newElapsed >= attack) return [1, { stage: 'decay', value: 1, elapsed: 0 }]
    return [newVal, { stage: 'attack', value: newVal, elapsed: newElapsed }]
  }

  if (state.stage === 'decay') {
    const newElapsed = state.elapsed + dt
    const t = Math.min(1, newElapsed / decay)
    const newVal = 1 + (sustain - 1) * expCurve(t, bend)
    if (newElapsed >= decay) return [sustain, { stage: 'sustain', value: sustain, elapsed: 0 }]
    return [newVal, { stage: 'decay', value: newVal, elapsed: newElapsed }]
  }

  return [sustain, { stage: 'sustain', value: sustain, elapsed: state.elapsed + dt }]
}
