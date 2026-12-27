/**
 * prime-signal — Signal processing for game feel and real-time systems.
 */

/**
 * Smoothly damps a value toward a target. No overshoot.
 *
 * @remarks
 * Critically damped spring approximation:
 *   omega = 2 / smoothTime
 *   k = 1 + omega·dt + 0.48·omega²·dt² + 0.235·omega³·dt³
 *   change = current − target
 *   temp = (velocity + omega·change)·dt
 *   newVelocity = (velocity − omega·temp) / k
 *   newValue = target + (change + temp) / k
 *
 * @param current - Current value
 * @param target - Target to approach
 * @param velocity - Velocity from the previous frame
 * @param smoothTime - Approx time to reach target (seconds)
 * @param dt - Delta time (seconds)
 * @returns `[newValue, newVelocity]` — store both for the next frame
 *
 * @example
 * // Accumulate over frames with reduce:
 * const [pos] = Array.from({ length: 60 }).reduce(
 *   ([p, v]: [number, number]) => smoothdamp(p, 10, v, 0.3, 0.016),
 *   [0, 0] as [number, number]
 * )
 */
export const smoothdamp = (
  current: number,
  target: number,
  velocity: number,
  smoothTime: number,
  dt: number,
): [number, number] => {
  if (dt <= 0) return [current, velocity]
  const st = Math.max(smoothTime, 1e-4)
  const omega = 2 / st
  const x = omega * dt
  const k = 1 + x + 0.48 * x * x + 0.235 * x * x * x
  const change = current - target
  const temp = (velocity + omega * change) * dt
  const newVel = (velocity - omega * temp) / k
  const newVal = target + (change + temp) / k
  return [newVal, newVel]
}

/**
 * Spring simulation — Hooke's law with damping. Allows overshoot.
 *
 * @remarks
 * Symplectic Euler:
 *   force = −stiffness × (position − target) − damping × velocity
 *   velocity += force × dt
 *   position += velocity × dt
 *
 * Critical damping: damping = 2 × √stiffness (mass = 1).
 * Lower damping → oscillation. Higher → overdamped (slow).
 *
 * @param position - Current position
 * @param velocity - Current velocity
 * @param target - Target position
 * @param stiffness - Spring constant. Typical: 50–500.
 * @param damping - Damping. Critical: 2×√stiffness.
 * @param dt - Delta time (seconds)
 * @returns `[newPosition, newVelocity]` — store both for the next frame
 *
 * @example
 * const [pos] = Array.from({ length: 60 }).reduce(
 *   ([p, v]: [number, number]) => spring(p, v, 10, 100, 20, 0.016),
 *   [0, 0] as [number, number]
 * )
 */
export const spring = (
  position: number,
  velocity: number,
  target: number,
  stiffness: number,
  damping: number,
  dt: number,
): [number, number] => {
  if (dt <= 0) return [position, velocity]
  const force = -stiffness * (position - target) - damping * velocity
  const newVel = velocity + force * dt
  const newPos = position + newVel * dt
  return [newPos, newVel]
}

/**
 * Exponential low-pass filter — smooths noisy input.
 *
 * @remarks
 * One-pole IIR:
 *   alpha = 1 − e^(−dt / timeConstant)
 *   output = previous + alpha × (input − previous)
 *
 * Higher timeConstant → more smoothing (slower response).
 *
 * @param previous - Last filtered value (store between calls)
 * @param input - New raw input
 * @param timeConstant - RC time constant (seconds)
 * @param dt - Delta time (seconds)
 * @returns New filtered value
 *
 * @example
 * const filtered = Array.from({ length: 60 }).reduce(
 *   (prev: number) => lowPass(prev, 1.0, 0.1, 0.016),
 *   0
 * )
 */
export const lowPass = (
  previous: number,
  input: number,
  timeConstant: number,
  dt: number,
): number => {
  if (dt <= 0) return previous
  const alpha = lowPassCoefficient(timeConstant, dt)
  return previous + alpha * (input - previous)
}

/**
 * How far {@link lowPassStep} goes towards its input in one step, for a time constant that stays the same.
 *
 * @remarks
 *   coefficient = 1 − e^(−dt / timeConstant)
 *
 * For a cutoff in Hz, `timeConstant` is 1 / (2π × cutoff).
 *
 * @param timeConstant - RC time constant (seconds). 0 and less counts as 1e-6.
 * @param dt - Delta time (seconds). 0 and less gives 0, which stands still.
 * @returns The coefficient, from 0 to 1.
 *
 * @example
 * lowPassStep(0.2, 1, lowPassCoefficient(0.1, 0.016)) // the same as lowPass(0.2, 1, 0.1, 0.016)
 */
export const lowPassCoefficient = (timeConstant: number, dt: number): number =>
  dt <= 0 ? 0 : 1 - Math.exp(-dt / Math.max(timeConstant, 1e-6))

/**
 * {@link lowPass} with a coefficient that {@link lowPassCoefficient} has worked out before.
 *
 * @remarks output = previous + coefficient × (input − previous)
 *
 * @param previous - Last filtered value (store between calls)
 * @param input - New raw input
 * @param coefficient - How far to go, from 0 to 1.
 * @returns New filtered value
 *
 * @example
 * lowPassStep(1, 3, 0.25) // 1.5
 */
export const lowPassStep = (previous: number, input: number, coefficient: number): number =>
  previous + coefficient * (input - previous)

/**
 * Exponential high-pass filter — isolates fast changes, removes DC offset.
 *
 * @remarks
 * HP = input − LP(input)
 * Passes rapid changes, blocks slow drift.
 *
 * @param previousLp - Last low-pass state (from previous frame)
 * @param input - New raw input
 * @param timeConstant - Cutoff time constant (seconds)
 * @param dt - Delta time (seconds)
 * @returns `[output, newLpState]` — store `newLpState` for the next frame
 *
 * @example
 * const [fast] = Array.from({ length: 60 }).reduce(
 *   ([, lp]: [number, number]) => highPass(lp, rawInput, 0.05, 0.016),
 *   [0, 0] as [number, number],
 * )
 */
export const highPass = (
  previousLp: number,
  input: number,
  timeConstant: number,
  dt: number,
): [number, number] => {
  const newLp = lowPass(previousLp, input, timeConstant, dt)
  return [input - newLp, newLp]
}

/**
 * Apply deadzone and response curve to a raw axis value.
 *
 * @remarks
 * Given raw value r in [−1, 1]:
 *   if |r| < deadzone → 0
 *   else → sign × ((|r| − deadzone) / (1 − deadzone))^curve
 *
 * curve=1 → linear, curve=2 → quadratic, curve=0.5 → sqrt
 *
 * @param value - Raw axis in [−1, 1]
 * @param dz - Deadzone threshold in [0, 1)
 * @param curve - Response curve exponent (default 1.0)
 * @returns Processed value in [−1, 1]
 *
 * @example
 * deadzone(0.05, 0.1)  // 0 — inside deadzone
 * deadzone(1.0, 0.1)   // 1 — full deflection
 */
export const deadzone = (value: number, dz: number, curve = 1.0): number => {
  const v = Math.max(-1, Math.min(1, value))
  const d = Math.max(0, Math.min(0.9999, dz))
  const c = Math.max(0.01, curve)
  const abs = Math.abs(v)
  if (abs < d) return 0
  const t = (abs - d) / (1 - d)
  return Math.sign(v) * Math.pow(t, c)
}

// ── Vec2 / Vec3 variants ─────────────────────────────────────────────────────

/** Vec2 as a tuple. */
export type Vec2 = [number, number]

/** Vec3 as a tuple. */
export type Vec3 = [number, number, number]

/**
 * Smoothdamp for Vec2. Component-wise application of {@link smoothdamp}.
 *
 * @param current - Current position [x, y]
 * @param target - Target position [x, y]
 * @param velocity - Current velocity [vx, vy]
 * @param smoothTime - Approx time to reach target (seconds)
 * @param dt - Delta time (seconds)
 * @returns `[newPosition, newVelocity]`
 */
export const smoothdampVec2 = (
  current: Vec2,
  target: Vec2,
  velocity: Vec2,
  smoothTime: number,
  dt: number,
): [Vec2, Vec2] => {
  const [x, vx] = smoothdamp(current[0], target[0], velocity[0], smoothTime, dt)
  const [y, vy] = smoothdamp(current[1], target[1], velocity[1], smoothTime, dt)
  return [[x, y], [vx, vy]]
}

/**
 * Smoothdamp for Vec3. Component-wise application of {@link smoothdamp}.
 *
 * @param current - Current position [x, y, z]
 * @param target - Target position [x, y, z]
 * @param velocity - Current velocity [vx, vy, vz]
 * @param smoothTime - Approx time to reach target (seconds)
 * @param dt - Delta time (seconds)
 * @returns `[newPosition, newVelocity]`
 */
export const smoothdampVec3 = (
  current: Vec3,
  target: Vec3,
  velocity: Vec3,
  smoothTime: number,
  dt: number,
): [Vec3, Vec3] => {
  const [x, vx] = smoothdamp(current[0], target[0], velocity[0], smoothTime, dt)
  const [y, vy] = smoothdamp(current[1], target[1], velocity[1], smoothTime, dt)
  const [z, vz] = smoothdamp(current[2], target[2], velocity[2], smoothTime, dt)
  return [[x, y, z], [vx, vy, vz]]
}

/**
 * Spring for Vec2. Component-wise application of {@link spring}.
 *
 * @param position - Current position [x, y]
 * @param velocity - Current velocity [vx, vy]
 * @param target - Target position [x, y]
 * @param stiffness - Spring constant
 * @param damping - Damping coefficient
 * @param dt - Delta time (seconds)
 * @returns `[newPosition, newVelocity]`
 */
export const springVec2 = (
  position: Vec2,
  velocity: Vec2,
  target: Vec2,
  stiffness: number,
  damping: number,
  dt: number,
): [Vec2, Vec2] => {
  const [x, vx] = spring(position[0], velocity[0], target[0], stiffness, damping, dt)
  const [y, vy] = spring(position[1], velocity[1], target[1], stiffness, damping, dt)
  return [[x, y], [vx, vy]]
}

/**
 * Spring for Vec3. Component-wise application of {@link spring}.
 *
 * @param position - Current position [x, y, z]
 * @param velocity - Current velocity [vx, vy, vz]
 * @param target - Target position [x, y, z]
 * @param stiffness - Spring constant
 * @param damping - Damping coefficient
 * @param dt - Delta time (seconds)
 * @returns `[newPosition, newVelocity]`
 */
export const springVec3 = (
  position: Vec3,
  velocity: Vec3,
  target: Vec3,
  stiffness: number,
  damping: number,
  dt: number,
): [Vec3, Vec3] => {
  const [x, vx] = spring(position[0], velocity[0], target[0], stiffness, damping, dt)
  const [y, vy] = spring(position[1], velocity[1], target[1], stiffness, damping, dt)
  const [z, vz] = spring(position[2], velocity[2], target[2], stiffness, damping, dt)
  return [[x, y, z], [vx, vy, vz]]
}

/** State of {@link svfStep}. Thread it forward from sample to sample. */
export type SvfState = {
  /** Charge of the band-pass integrator. */
  readonly band: number
  /** Charge of the low-pass integrator. */
  readonly low: number
}

/** The three outputs of {@link svfStep}, all from the same input sample. */
export type SvfOutput = {
  /** What is below the cutoff. */
  readonly low: number
  /** What is around the cutoff. */
  readonly band: number
  /** What is above the cutoff. */
  readonly high: number
}

/** A filter that has heard nothing yet. */
export const SVF_REST: SvfState = { band: 0, low: 0 }

/**
 * Resonant state-variable filter: low-pass, band-pass and high-pass, 12 dB per octave.
 *
 * Uses trapezoidal integration, so it stays stable and in tune while the cutoff moves every sample.
 *
 * @remarks
 *   g = tan(π × cutoff / sampleRate),  k = 1 / q
 *   v3 = input − s_low
 *   band = (s_band + g × v3) / (1 + g × (g + k))
 *   low  = s_low + g × band
 *   high = input − k × band − low
 *   s_band' = 2 × band − s_band,  s_low' = 2 × low − s_low
 *
 * Rust counts with 32 bits here and TypeScript with 64. For the same input a result differs from the one in Rust by at
 * most 1e-4, or by 1e-4 of its size when it is larger than 1.
 *
 * @param state - State after the sample before, {@link SVF_REST} at the start
 * @param input - New input sample
 * @param cutoff - Cutoff in Hz, clamped to [1 Hz, 0.49 × sampleRate]
 * @param q - Resonance, at least 0.01. `1/√2` is flat, higher values lift the cutoff by a factor of `q`
 * @param sampleRate - Samples per second
 * @returns `[output, newState]` — thread `newState` into the next call
 *
 * @example
 * const [out] = Array.from({ length: 4_800 }).reduce<[SvfOutput, SvfState]>(
 *   ([, state]) => svfStep(state, 1, 200, 0.7, 48_000),
 *   [{ low: 0, band: 0, high: 0 }, SVF_REST],
 * )
 * // a steady input is all low: out.low ≈ 1, out.high ≈ 0
 */
export const svfStep = (
  state: SvfState,
  input: number,
  cutoff: number,
  q: number,
  sampleRate: number,
): [SvfOutput, SvfState] => {
  const rate = Math.max(sampleRate, 1)
  const g = Math.tan(Math.PI * Math.max(1 / rate, Math.min(0.49, cutoff / rate)))
  const k = 1 / Math.max(q, 0.01)
  const band = (state.band + g * (input - state.low)) / (1 + g * (g + k))
  const low = state.low + g * band
  return [
    { low, band, high: input - k * band - low },
    { band: 2 * band - state.band, low: 2 * low - state.low },
  ]
}

// ── Ladder ───────────────────────────────────────────────────────────────────

/** State of {@link ladderStep}: the charge of the four stages, in the order the sound goes through them. */
export type LadderState = Readonly<{ stages: readonly [number, number, number, number] }>

/** The two outputs of {@link ladderStep}, both from the same input sample. */
export type LadderOutput = Readonly<{
  /** After two stages: 12 dB per octave. */
  low12: number
  /** After all four stages: 24 dB per octave. */
  low24: number
}>

/** A ladder that has heard nothing yet. */
export const LADDER_REST: LadderState = { stages: [0, 0, 0, 0] }

/**
 * Ladder filter: a resonant low-pass of 24 dB per octave, with what is left after 12 dB next to it.
 *
 * Four one-pole low-passes in a row, and what comes out goes back to the front upside down. Uses trapezoidal
 * integration and solves the loop, so it stays in tune while the cutoff moves every sample. What goes into the first
 * stage is bent by tanh. That gives loud sounds the warmth of the analog ones, and keeps the resonance from growing
 * without end.
 *
 * @remarks
 *   g = tan(π × cutoff / sampleRate),  h = g / (1 + g),  k = 4 × resonance
 *   s = (h³ s1 + h² s2 + h s3 + s4) / (1 + g)
 *   u = tanh((input − k × s) / (1 + k × h⁴))
 *   each stage:  v = h × (x − s_n),  y = v + s_n,  s_n' = y + v
 *
 * Resonance takes level away below the cutoff, by 1 / (1 + 4 × resonance) for quiet sounds.
 *
 * High up it is darker than an analog one, as every filter of this kind: it treats a frequency f as
 * tan(π × f / sampleRate) × sampleRate / π. With a cutoff of 1 kHz at 48 kHz, that takes another 0.7 dB at 4 kHz, 3 dB
 * at 8 kHz and 17 dB at 16 kHz.
 *
 * @param state - State after the sample before, {@link LADDER_REST} at the start.
 * @param input - An input of 1 is bent audibly, one of 0.1 hardly.
 * @param cutoff - Cutoff in Hz, clamped to [1, 0.49 × sampleRate].
 * @param resonance - 0 is none. Above 1 the filter sings at the cutoff by itself, once it has heard something: a sine of
 *   0.11 at 1.05 and of 0.21 at 1.25. The closer to 1, the slower it gets there, and at 1 it still fades out. Clamped to
 *   [0, 1.25].
 * @param sampleRate - Sample rate in Hz. Below 1 counts as 1.
 * @returns `[output, newState]` — thread `newState` into the next call. With a cutoff of up to a quarter of the sample
 *   rate, no output is above 1. {@link ladderTunedStep} is the same without working out the cutoff every time.
 *
 * @example
 * const [out] = ladderStep(LADDER_REST, 0.1, 200, 0, 48_000)
 * out.low24 // hardly anything yet
 */
export const ladderStep = (
  state: LadderState, input: number, cutoff: number, resonance: number, sampleRate: number,
): [LadderOutput, LadderState] => ladderTunedStep(state, input, ladderTuning(cutoff, resonance, sampleRate))

/**
 * Cutoff and resonance of a ladder, worked out by {@link ladderTuning} for {@link ladderTunedStep}.
 *
 * The names in brackets are those of the math of {@link ladderStep}.
 */
export type LadderTuning = Readonly<{
  /** How much of a change each stage lets through in one sample (h). */
  pass: number
  /** How much of what a stage holds counts for the loop (1 / (1 + g)). */
  hold: number
  /** How much goes back to the front (k). */
  feedback: number
  /** What the loop leaves of the input (1 / (1 + k × h⁴)). */
  share: number
}>

/**
 * Works out cutoff and resonance once, for as many samples as they stay the same.
 *
 * This is the slow part of {@link ladderStep}. A cutoff that moves can be worked out every 16 or 32 samples.
 *
 * @param cutoff - Cutoff in Hz, as in {@link ladderStep}.
 * @param resonance - As in {@link ladderStep}.
 * @param sampleRate - Sample rate in Hz. Below 1 counts as 1.
 * @returns What {@link ladderTunedStep} needs.
 *
 * @example
 * const tuning = ladderTuning(200, 0.5, 48_000)
 * const [out, next] = ladderTunedStep(LADDER_REST, 0.3, tuning)
 */
export const ladderTuning = (cutoff: number, resonance: number, sampleRate: number): LadderTuning => {
  const rate = Math.max(sampleRate, 1)
  const g = Math.tan(Math.PI * Math.min(0.49 * rate, Math.max(1, cutoff)) / rate)
  const hold = 1 / (1 + g)
  const pass = g * hold
  const feedback = 4 * Math.min(1.25, Math.max(0, resonance))
  return { pass, hold, feedback, share: 1 / (1 + feedback * pass ** 4) }
}

/**
 * {@link ladderStep} with a cutoff and resonance that {@link ladderTuning} has worked out before.
 *
 * @param state - State after the sample before, {@link LADDER_REST} at the start.
 * @param input - As in {@link ladderStep}.
 * @param tuning - Can change at any sample.
 * @returns `[output, newState]` — thread `newState` into the next call.
 *
 * @example
 * const tuning = ladderTuning(200, 0, 48_000)
 * const [out] = ladderTunedStep(LADDER_REST, 0.1, tuning)
 * out.low24 // hardly anything yet
 */
export const ladderTunedStep = (state: LadderState, input: number, tuning: LadderTuning): [LadderOutput, LadderState] => {
  const { pass, hold, feedback, share } = tuning
  const [s1, s2, s3, s4] = state.stages
  const stored = (((pass * s1 + s2) * pass + s3) * pass + s4) * hold
  const into = Math.tanh((input - feedback * stored) * share)
  const stage = (x: number, s: number): readonly [number, number] => {
    const v = pass * (x - s)
    return [v + s, 2 * v + s]
  }
  const [y1, next1] = stage(into, s1)
  const [y2, next2] = stage(y1, s2)
  const [y3, next3] = stage(y2, s3)
  const [y4, next4] = stage(y3, s4)
  return [{ low12: y2, low24: y4 }, { stages: [next1, next2, next3, next4] }]
}

// ── Delay ────────────────────────────────────────────────────────────────────

/**
 * Reads a delay line at a time that can lie between two samples, for combs, choruses, plucked strings and echoes.
 *
 * The caller owns the ring and writes each new sample over the oldest one. This only reads it.
 *
 * A loop that reads first and then writes what it read is one sample longer than `delay`, because the newest sample is
 * still the one before. For a string that sounds at `freq`, read at `sampleRate / freq − 1`.
 *
 * @remarks
 * The cubic through the four samples around that time (third-order Lagrange). With `a` the newest of them and `t` the
 * way from `b` to `c`:
 *   y = b + t × (c1 + t × (c2 + t × c3))
 *   c1 = c − a/3 − b/2 − d/6,  c2 = (a + c)/2 − b,  c3 = (d − a)/6 + (b − c)/2
 *
 * @param ring - The last samples. Fewer than 4 give 0.
 * @param newest - Index of the newest one. Beyond the end it goes round.
 * @param delay - How many samples to look back, clamped to [1, length − 3], because the curve needs a sample on either
 *   side.
 * @returns The sound at that time.
 *
 * @example
 * // The newest sample is 5, and the one before it wraps round to the end.
 * delayRead([5, 0, 1, 2, 3, 4], 0, 1.25) // 3.75
 */
export const delayRead = (ring: ArrayLike<number>, newest: number, delay: number): number => {
  const { length } = ring
  if (length < 4) return 0
  const samples = Math.max(1, Math.min(length - 3, delay))
  const whole = Math.floor(samples)
  const t = samples - whole
  const ago = (count: number): number => ring[(newest % length + length - count) % length] ?? 0
  const [a, b, c, d] = [ago(whole - 1), ago(whole), ago(whole + 1), ago(whole + 2)]
  const first = c - a / 3 - b / 2 - d / 6
  const second = (a + c) / 2 - b
  const third = (d - a) / 6 + (b - c) / 2
  return ((third * t + second) * t + first) * t + b
}

// ── Shaping ──────────────────────────────────────────────────────────────────

/**
 * Wave folder: what goes above 1 comes back down, and up again further on. Turn the input up for more overtones.
 *
 * It folds along a sine, and takes the mean over the way from the last sample to this one, which keeps most false tones
 * out. That delays the sound by half a sample and softens the highest tones a little.
 *
 * Pitch times level sets how far it can be driven: up to a third of the sample rate, false tones stay 50 dB below the
 * loudest overtone. At 48 kHz that is a level of 16 at 1 kHz, and 4 at 4 kHz. Further up they soon get loud.
 *
 * @remarks
 *   m = (previous + input) / 2,  w = π/4 × (input − previous)
 *   y = sin(π/2 × m) × sin(w) / w
 *
 * which is the mean of sin(π/2 × x) between the two samples.
 *
 * @param previous - The input of the call before, 0 at the start.
 * @param input - 1 gets to the first fold, 3 to the second, 5 to the third.
 * @returns A value in [-1, 1]. Keep `input` for the next call.
 *
 * @example
 * foldStep(1, 1) // 1
 * foldStep(2, 2) // ≈ 0
 */
export const foldStep = (previous: number, input: number): number => {
  const way = Math.PI / 4 * (input - previous)
  const mean = Math.abs(way) < 0.01 ? 1 - way * way / 6 : Math.sin(way) / way
  return Math.sin(Math.PI / 4 * (previous + input)) * mean
}

/**
 * Soft limiter: leaves everything up to `knee` as it is and bends what is louder, so that nothing gets above 1.
 *
 * It has no memory. Loud sounds get overtones, as from a warm amplifier, and high ones false tones too. With a knee of
 * 0.8 those stay 40 dB below the sound while pitch times level is at most a sixth of the sample rate: at 48 kHz a level
 * of 8 at 1 kHz, and 2 at 4 kHz. A lower knee bends more gently and makes fewer.
 *
 * @remarks
 *   y = x,  if |x| ≤ knee
 *   y = sign(x) × (knee + (1 − knee) × tanh((|x| − knee) / (1 − knee))),  otherwise
 *
 * The slope is 1 on both sides of the knee, so there is no corner.
 *
 * @param x - The sound.
 * @param knee - Clamped to [0, 1]. With 1 everything above is cut off, with 0 all of it is bent.
 * @returns A value in [-1, 1].
 *
 * @example
 * softLimit(0.5, 0.8) // 0.5
 * softLimit(100, 0.8) // 1
 */
export const softLimit = (x: number, knee: number): number => {
  const from = Math.min(1, Math.max(0, knee))
  const level = Math.abs(x)
  if (level <= from) return x
  const room = 1 - from
  return Math.sign(x) * (room <= 0 ? 1 : Math.min(1, from + room * Math.tanh((level - from) / room)))
}
