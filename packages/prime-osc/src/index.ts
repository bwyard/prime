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

/**
 * What to add to a wave to round off a jump of any height, anywhere in its turn. For waves of your own.
 *
 * It reaches two samples to each side of the jump, and is 0 everywhere else. Add one for every jump. Up to a step of a
 * quarter, each stands for itself.
 *
 * @remarks
 *   y = height / 2 × (residual((1 − frac(phase − at)) / step) − residual(frac(phase − at) / step))
 *
 * @param phase - Where the wave is, from 0 to 1.
 * @param at - Where the jump is, from 0 to 1.
 * @param height - How far it goes up, less than 0 for down.
 * @param step - How far the phase goes in one sample, freq / sampleRate. With 0 or less nothing is rounded off.
 * @returns The correction to add.
 *
 * @example
 * // The jump of a saw at the end of its turn, which goes down by 2.
 * const saw = 2 * phase - 1 + jumpRounding(phase, 0, -2, freq / sampleRate)
 */
export const jumpRounding = (phase: number, at: number, height: number, step: number): number =>
  0.5 * height * polyBlep(turnForward(phase - at), step)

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
 * The mean is 2 × width − 1, so a narrow pulse sits far below 0, and a width that jumps makes a thump. Take the mean away
 * where that matters.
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
  /**
   * Level in [0, 1] of the last step. In the release it stays the level where that began, so take the level from what
   * {@link adsrStep} returns.
   */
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

/**
 * Starts a note again from the level its envelope has now, so that it does not click. {@link adsrStep} by itself starts
 * from 0.
 *
 * Give the state that comes back to the next step, with the gate on. It goes to the peak at its usual speed, so from
 * halfway up it takes half the attack.
 *
 * @remarks
 *   level = value × (1 − curve(elapsed / release)) in the release, and value in every other stage
 *   new state: attack, with elapsed = level × attack
 *
 * @param state - State of a note at any stage. One at rest gives the start of a new note.
 * @param params - The parameters the envelope runs with.
 * @param bend - The one given to {@link adsrCurveStep}, or 0 with {@link adsrStep}.
 * @returns The state for the next step.
 *
 * @example
 * const params = { attack: 0.1, decay: 0.1, sustain: 0.7, release: 0.2 }
 * // Halfway through the release, 0.35 is left of 0.7.
 * adsrRestart({ stage: 'release', value: 0.7, elapsed: 0.1 }, params, 0) // value ≈ 0.35
 */
export const adsrRestart = (state: AdsrState, params: AdsrParams, bend: number): AdsrState => {
  const left = state.stage === 'release' ? 1 - expCurve(state.elapsed / Math.max(params.release, 1e-4), bend) : 1
  const level = Math.min(1, Math.max(0, state.value * left))
  return { stage: 'attack', value: level, elapsed: level * Math.max(params.attack, 1e-4) }
}

// ── Hard sync ────────────────────────────────────────────────────────────────

/** Phase and step of the slow wave, how many turns of the fast one fit into one of it, and how many are over. */
type Synced = Readonly<{ next: number; step: number; ratio: number; along: number; last: number; end: number }>

const synced = (phase: number, freq: number, wanted: number, sampleRate: number): Synced => {
  const step = phaseStep(freq, sampleRate)
  const next = turn(phase + step)
  const ratio = Math.min(Math.max(wanted, 1), 0.5 / Math.max(step, 2 ** -23))
  const last = Math.ceil(ratio) - 1
  return { next, step, ratio, along: next * ratio, last, end: ratio - last }
}

/** Rounds off upward jumps of height 2, which are `at` in every turn of the fast wave from `first` to `last`. */
const syncRounding = ({ step: slow, ratio, along }: Synced, at: number, first: number, last: number): number => {
  const step = slow * ratio
  if (step <= 0 || first > last) return 0
  // Counted in whole turns, so that rounding cannot add or lose a jump.
  const behind = Math.floor(along - at)
  const ahead = behind + 1
  const near = (distance: number): number => blepResidual(distance / step)
  const within = (count: number, distance: number): number => count >= first && count <= last ? near(distance) : 0
  // Those in this turn of the slow wave, the first of its next turn, and the last of the one before.
  return within(ahead, ahead + at - along) + near(ratio - along + first + at)
    - within(behind, along - behind - at) - near(along + ratio - last - at)
}

/**
 * Sawtooth with hard sync: one at `ratio` times the pitch that starts again with every turn of the pitch itself.
 *
 * The pitch stays, and `ratio` moves the overtones. Turning it while the note sounds gives the known sync sweep.
 *
 * @remarks
 *   d = freq / sampleRate,  newPhase = frac(phase + d),  p = newPhase × ratio
 *   y = 2 × frac(p) − 1, with every jump rounded off as in {@link sawStep}, less its mean
 *
 * The last turn only gets to `e = ratio − ⌈ratio⌉ + 1`, so the jump at the start has the height 2e, and the mean is
 * (e² − e) / ratio.
 *
 * @param phase - Current phase in [0, 1).
 * @param freq - Frequency in Hz. Below 0 counts as 0, above half the sample rate as half.
 * @param ratio - How many times faster the saw is. Below 1 counts as 1, which is {@link sawStep}. `ratio × freq` above
 *   half the sample rate counts as half. High up, false tones become as loud as overtones: at 48 kHz, stay below about
 *   9 kHz, where the loudest is still 40 dB below the loudest overtone.
 * @param sampleRate - Sample rate in Hz.
 * @returns `[sample, newPhase]` — thread `newPhase` into the next call.
 *
 * @example
 * syncSawStep(0.49, 480, 2.5, 48_000) // ≈ [-0.4, 0.5]
 */
export const syncSawStep = (phase: number, freq: number, ratio: number, sampleRate: number): [number, number] => {
  const wave = synced(phase, freq, ratio, sampleRate)
  const { next, step, along, last, end } = wave
  const mean = (end * end - end) / wave.ratio
  const plain = 2 * (along - Math.floor(along)) - 1
  return [plain - syncRounding(wave, 0, 1, last) - end * polyBlep(next, step) - mean, next]
}

/**
 * Pulse wave with hard sync: one at `ratio` times the pitch that starts again with every turn of the pitch itself.
 *
 * @remarks
 *   d = freq / sampleRate,  newPhase = frac(phase + d),  p = newPhase × ratio
 *   y = square(frac(p), width), with every jump rounded off as in {@link pulseStep}
 *
 * The mean is not 0, and it moves with `ratio` and `width`.
 *
 * @param phase - Current phase in [0, 1).
 * @param freq - Frequency in Hz, as in {@link syncSawStep}.
 * @param ratio - How many times faster the pulse is, as in {@link syncSawStep}. With 1 it is {@link pulseStep}.
 * @param sampleRate - Sample rate in Hz.
 * @param width - Share of a turn that is up, clamped to [0.001, 0.999]. 0.5 is a square wave.
 * @returns `[sample, newPhase]` — thread `newPhase` into the next call.
 *
 * @example
 * syncPulseStep(0.49, 480, 2.5, 48_000, 0.5) // ≈ [1, 0.5]
 */
export const syncPulseStep = (phase: number, freq: number, ratio: number, sampleRate: number, width: number): [number, number] => {
  const wave = synced(phase, freq, ratio, sampleRate)
  const { next, step, along, last, end } = wave
  const up = Math.min(0.999, Math.max(0.001, width))
  const plain = along - Math.floor(along) < up ? 1 : -1
  // Where the last turn ends before it falls, it is still up and there is no jump at the start.
  const [lastFall, start] = end > up ? [last, polyBlep(next, step)] : [last - 1, 0]
  return [plain + syncRounding(wave, 0, 1, last) - syncRounding(wave, up, 0, lastFall) + start, next]
}

// ── Notes ────────────────────────────────────────────────────────────────────

/**
 * Frequency of a note number, tuned to A4 = 440 Hz in equal steps.
 *
 * @remarks f = 440 × 2^((note − 69) / 12)
 *
 * @param note - Note number as in MIDI. Numbers between two notes are fine: 0.01 is one cent.
 * @returns Frequency in Hz.
 *
 * @example
 * noteToFreq(69) // 440
 * noteToFreq(60) // ≈ 261.6256
 */
export const noteToFreq = (note: number): number => 440 * 2 ** ((note - 69) / 12)

/**
 * Note number of a frequency, the way back from {@link noteToFreq}.
 *
 * @remarks note = 69 + 12 × log2(f / 440)
 *
 * @param freq - Frequency in Hz. 0 and less gives the note of the smallest positive number in Rust, about -1549.
 * @returns Note number, which can lie between two notes.
 *
 * @example
 * freqToNote(880) // 81
 */
export const freqToNote = (freq: number): number => 69 + 12 * Math.log2(Math.max(freq, 2 ** -126) / 440)
