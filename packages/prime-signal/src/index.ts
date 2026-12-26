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
  const tc = Math.max(timeConstant, 1e-6)
  const alpha = 1 - Math.exp(-dt / tc)
  return previous + alpha * (input - previous)
}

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
