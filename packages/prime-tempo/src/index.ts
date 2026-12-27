/**
 * prime-tempo — Musical time: beats, seconds, samples, ticks, bars and rhythm.
 *
 * - A beat is what the tempo counts: at 120 BPM a beat lasts half a second.
 * - Beats, bars, samples, ticks and steps count from 0. All of them can be below 0, for a count-in.
 * - Nothing is rounded unless the name says so, because only the caller knows which side to round to.
 * - Rust uses `f64` here, which is what a JavaScript number is, so every result is the same to the last bit.
 * - A tempo, sample rate, bar length or tick count of 0 or less has no meaning, and gives a result without meaning.
 *   The functions for steps and loops say what they give then: `NaN`, or `false`.
 */

const SECONDS_PER_MINUTE = 60

// ── Seconds ──────────────────────────────────────────────────────────────────

/**
 * How long a number of beats lasts, in seconds.
 *
 * @remarks
 *   seconds = beats × 60 / bpm
 *
 * @param beats - Number of beats, also below 0
 * @param bpm - Tempo in beats per minute, above 0
 *
 * @example
 * beatsToSeconds(4, 120) // 2
 */
export const beatsToSeconds = (beats: number, bpm: number): number =>
  beats * SECONDS_PER_MINUTE / bpm

/**
 * How many beats fit in a number of seconds.
 *
 * @remarks
 *   beats = seconds × bpm / 60
 *
 * @param seconds - Time in seconds, also below 0
 * @param bpm - Tempo in beats per minute, above 0
 *
 * @example
 * secondsToBeats(2, 120) // 4
 */
export const secondsToBeats = (seconds: number, bpm: number): number =>
  seconds * bpm / SECONDS_PER_MINUTE

// ── Samples ──────────────────────────────────────────────────────────────────

/**
 * How many samples one beat lasts. Not rounded, so beats that are added up stay in time.
 *
 * @remarks
 *   samples per beat = sampleRate × 60 / bpm
 *
 * @param bpm - Tempo in beats per minute, above 0
 * @param sampleRate - Samples per second, above 0
 *
 * @example
 * samplesPerBeat(120, 48_000) // 24_000
 */
export const samplesPerBeat = (bpm: number, sampleRate: number): number =>
  sampleRate * SECONDS_PER_MINUTE / bpm

/**
 * The sample at which a beat falls. Not rounded.
 *
 * @remarks
 *   samples = beats × sampleRate × 60 / bpm
 *
 * @param beats - Number of beats, also below 0
 * @param bpm - Tempo in beats per minute, above 0
 * @param sampleRate - Samples per second, above 0
 *
 * @example
 * beatsToSamples(1.5, 120, 48_000) // 36_000
 */
export const beatsToSamples = (beats: number, bpm: number, sampleRate: number): number =>
  beats * samplesPerBeat(bpm, sampleRate)

/**
 * How many beats a number of samples lasts. While a tempo changes, add these up block by block.
 *
 * @remarks
 *   beats = samples × bpm / (sampleRate × 60)
 *
 * @param samples - Number of samples, also below 0
 * @param bpm - Tempo in beats per minute, above 0
 * @param sampleRate - Samples per second, above 0
 *
 * @example
 * samplesToBeats(36_000, 120, 48_000) // 1.5
 */
export const samplesToBeats = (samples: number, bpm: number, sampleRate: number): number =>
  samples * bpm / (sampleRate * SECONDS_PER_MINUTE)

// ── Ticks ────────────────────────────────────────────────────────────────────

/**
 * Beats in ticks. Not rounded: round up for the first tick at or after a moment.
 *
 * @remarks
 *   ticks = beats × ticksPerBeat
 *
 * @param beats - Number of beats, also below 0
 * @param ticksPerBeat - Ticks in one beat, for example 24 for a MIDI clock
 *
 * @example
 * beatsToTicks(-0.5, 960) // -480
 */
export const beatsToTicks = (beats: number, ticksPerBeat: number): number =>
  beats * ticksPerBeat

/**
 * The tick closest to a beat. Exactly between two ticks it is the later one, also below 0.
 *
 * @remarks
 *   tick = ⌊beats × ticksPerBeat + ½⌋
 *
 * @param beats - Number of beats, also below 0
 * @param ticksPerBeat - Ticks in one beat
 *
 * @example
 * beatsToNearestTick(1 / 3, 100) // 33
 * beatsToNearestTick(0.5, 1) // 1
 * beatsToNearestTick(-0.5, 1) // 0
 */
export const beatsToNearestTick = (beats: number, ticksPerBeat: number): number => {
  const ticks = beatsToTicks(beats, ticksPerBeat)
  const below = Math.floor(ticks)
  // `Math.round` gives -0 from -0.5 up to 0, where Rust gives 0.
  return ticks - below < 0.5 ? below : below + 1
}

/**
 * Ticks in beats.
 *
 * @remarks
 *   beats = ticks / ticksPerBeat
 *
 * @param ticks - Number of ticks, also below 0
 * @param ticksPerBeat - Ticks in one beat, above 0
 *
 * @example
 * ticksToBeats(1_440, 960) // 1.5
 */
export const ticksToBeats = (ticks: number, ticksPerBeat: number): number =>
  ticks / ticksPerBeat

// ── Bars ─────────────────────────────────────────────────────────────────────

/** What is left after whole lengths are taken away, counted up from the line before: `rem_euclid` in Rust. */
const remainder = (beats: number, length: number): number => {
  const left = beats % length
  return left < 0 ? left + length : left
}

/**
 * The bar a beat falls in, and the beat inside that bar. Both count from 0.
 *
 * Before beat 0 the bars are −1, −2 and so on, and the beat inside a bar still counts up from its bar line.
 *
 * @remarks
 *   bar = ⌊beats / beatsPerBar⌋, beat = beats − bar × beatsPerBar
 *
 * @param beats - Beats since the start, also below 0
 * @param beatsPerBar - Length of a bar in beats, above 0
 * @returns `[bar, beat]`, where `bar` is a whole number and `0 ≤ beat < beatsPerBar`
 *
 * @example
 * barAndBeat(9.5, 4) // [2, 1.5]
 * barAndBeat(-1, 4) // [-1, 3]
 */
export const barAndBeat = (beats: number, beatsPerBar: number): [number, number] => {
  const left = remainder(beats, beatsPerBar)
  // A tiny step before a bar line is rounded onto it, and then belongs to the next bar.
  const beat = left < beatsPerBar ? left : 0
  // Adding 0 turns -0 into 0.
  return [Math.round((beats - beat) / beatsPerBar) + 0, beat + 0]
}

/**
 * Beats since the start for a beat inside a bar: the way back from {@link barAndBeat}.
 *
 * @remarks
 *   beats = bar × beatsPerBar + beat
 *
 * @param bar - Bar, counted from 0, also below 0
 * @param beat - Beat inside the bar, counted from 0
 * @param beatsPerBar - Length of a bar in beats
 *
 * @example
 * beatsAt(2, 1.5, 4) // 9.5
 * beatsAt(-1, 3, 4) // -1
 */
export const beatsAt = (bar: number, beat: number, beatsPerBar: number): number =>
  bar * beatsPerBar + beat

// ── Steps ────────────────────────────────────────────────────────────────────

/** Rounded down to a whole number of 1 or more. `NaN` when there is none. */
const count = (number: number): number => {
  const whole = Math.floor(number)
  return whole >= 1 && Number.isFinite(whole) ? whole : NaN
}

/**
 * Whether a step has a hit, when a number of hits is spread over a loop of steps as evenly as whole steps allow.
 *
 * This is the Euclidean rhythm E(hits, steps). The gaps between hits differ by at most one step, and before the
 * rotation the first hit is on step 0.
 *
 * @remarks
 *   place = (⌊step⌋ − ⌊rotation⌋) mod steps, hit ⇔ (place × hits) mod steps < hits
 *
 * So hit number `n` is on step ⌈n × steps / hits⌉. Sources: E. Bjorklund, "The Theory of Rep-Rate Pattern Generation in
 * the SNS Timing System" (2003), and G. Toussaint, "The Euclidean Algorithm Generates Traditional Musical Rhythms"
 * (2005). Their algorithm gives the same loop, and may start it at another hit: E(5, 8) is `x.xx.xx.` there, and
 * `x.x.xx.x` here, which is `x.xx.xx.` with a rotation of −2.
 *
 * - A part behind the point is rounded down, so a position between two steps belongs to the first of them.
 * - As many hits as steps, or more: every step has one. No hits, or fewer: no step has one.
 * - Less than 1 step, or anything that is not a number: `false`. The same for a step, rotation or number of steps
 *   without end.
 * - Exact while `hits × steps` is at most 2⁵³.
 *
 * @param step - Step since the start, also below 0. The loop goes on in both directions
 * @param hits - Hits in one loop
 * @param steps - Steps in one loop
 * @param rotation - How many steps later the loop starts, also below 0 or more than the loop has
 *
 * @example
 * [0, 1, 2, 3, 4, 5, 6, 7].filter(step => euclideanHit(step, 3, 8, 0)) // [0, 3, 6]
 */
export const euclideanHit = (step: number, hits: number, steps: number, rotation: number): boolean => {
  const place = rotateStep(step, steps, rotation)
  const [whole, length] = [Math.floor(hits), count(steps)]
  // Apart, because a huge number of hits times the place has no end.
  const isFull = whole >= length && !Number.isNaN(place)
  return isFull || remainder(place * whole, length) < whole
}

/**
 * The step of a pattern that is played at a step, when the pattern goes round and starts later.
 *
 * Works for any pattern: look up the result in it.
 *
 * @remarks
 *   place = (⌊step⌋ − ⌊rotation⌋) mod steps
 *
 * - A part behind the point is rounded down.
 * - Less than 1 step, or anything that is not a number or has no end: `NaN`.
 * - Exact while `steps` is at most 2⁵³, for every step and rotation.
 *
 * @param step - Step since the start, also below 0
 * @param steps - Steps in the pattern
 * @param rotation - How many steps later the pattern starts, also below 0 or more than the pattern has
 * @returns A whole number, `0 ≤ place < steps`
 *
 * @example
 * [0, 1, 2, 3].map(step => rotateStep(step, 4, 1)) // [3, 0, 1, 2]
 */
export const rotateStep = (step: number, steps: number, rotation: number): number => {
  const length = count(steps)
  // Each on its own first: the difference of two huge numbers is rounded.
  const place = remainder(remainder(Math.floor(step), length) - remainder(Math.floor(rotation), length), length)
  // With more than 2⁵³ steps a step before the end can be rounded onto it. Adding 0 turns -0 into 0.
  return place >= length ? 0 : place + 0
}

// ── Inside a step ────────────────────────────────────────────────────────────

/** The largest number below 1. */
const JUST_BELOW_ONE = 1 - Number.EPSILON / 2

/**
 * The repeat a position falls in, when every step is cut into equal repeats, and the place inside that repeat.
 *
 * @remarks
 *   repeat = ⌊(position − ⌊position⌋) × repeats⌋, place = (position − ⌊position⌋) × repeats − repeat
 *
 * - The start of a repeat, from {@link ratchetPosition}, is in that repeat at place 0, however it was rounded. That
 *   holds as long as positions that far from 0 can tell two repeats apart.
 * - A part behind the point of `repeats` is rounded down.
 * - Less than 1 repeat, or anything that is not a number or has no end: `NaN` for both.
 *
 * @param position - Position in steps, also below 0
 * @param repeats - Repeats in one step. 1 leaves the step whole
 * @returns `[repeat, place]`, where `repeat` is a whole number from 0 up to `repeats`, without `repeats` itself, and
 * `0 ≤ place < 1`
 *
 * @example
 * ratchet(2.625, 4) // [2, 0.5]
 * ratchet(-0.25, 2) // [1, 0.5]
 */
export const ratchet = (position: number, repeats: number): [number, number] => {
  const whole = count(repeats)
  const step = Math.floor(position)
  const start = (repeat: number): number => ratchetPosition(step, repeat, whole)
  // A tiny step before the next step is rounded onto it.
  const inside = Math.min(position - step, JUST_BELOW_ONE)
  // Rounding can put a position next to a line on the wrong side of it.
  const near = Math.floor(inside * whole)
  const repeat = near + 1 < whole && start(near + 1) <= position
    ? near + 1
    : start(near) > position ? near - 1 : near
  const place = (position - start(repeat)) * whole
  return [repeat, Math.min(Math.max(place, 0), JUST_BELOW_ONE) + 0]
}

/**
 * Where a repeat inside a step starts: the way back from {@link ratchet}.
 *
 * @remarks
 *   position = step + repeat / repeats
 *
 * - A repeat outside the step goes on in the steps next to it.
 * - A part behind the point of `repeats` is rounded down. With less than 1 repeat the result is `NaN`.
 *
 * @param step - The step, also below 0
 * @param repeat - Which repeat, counted from 0
 * @param repeats - Repeats in one step
 *
 * @example
 * [0, 1, 2, 3].map(repeat => ratchetPosition(5, repeat, 4)) // [5, 5.25, 5.5, 5.75]
 */
export const ratchetPosition = (step: number, repeat: number, repeats: number): number =>
  step + repeat / count(repeats)

// ── Swing ────────────────────────────────────────────────────────────────────

/** The length of a pair of steps. */
const PAIR = 2

/** The share that leaves every step where it is. */
const STRAIGHT = 0.5

/** How long the first step of a pair lasts, in steps. `NaN` when one of the two would have no length. */
const firstLength = (share: number): number =>
  share > 0 && share < 1 ? share * PAIR : NaN

const pairStart = (position: number): number =>
  Math.floor(position / PAIR) * PAIR

/**
 * When a position is played with swing: steps go in pairs, and the first of a pair takes a share of the pair.
 *
 * Steps 0 and 1 are a pair, 2 and 3 the next one. Every pair starts where it did, so even steps stay in place and odd
 * steps move. Positions between them move along evenly, and the order never changes.
 *
 * @remarks
 *   pair = 2 × ⌊position / 2⌋, place = position − pair
 *
 *   place < 1: pair + place × 2 × share
 *
 *   place ≥ 1: pair + 2 × share + (place − 1) × 2 × (1 − share)
 *
 * - A share of 0.5 returns the position itself, to the last bit.
 * - A share of 0 or less, of 1 or more, or `NaN`: `NaN`.
 * - A position that is not a number, or has no end, gives a moment that is not a number or has no end.
 *
 * @param position - Position in steps, also below 0
 * @param share - The part of a pair that its first step takes, above 0 and below 1. 0.5 is straight, above it the odd
 * steps are late, and 2/3 makes the first step twice as long as the second
 * @returns Position in steps
 *
 * @example
 * [0, 1, 2, 3].map(step => swing(step, 0.75)) // [0, 1.5, 2, 3.5]
 */
export const swing = (position: number, share: number): number => {
  const first = firstLength(share)
  const pair = pairStart(position)
  const place = position - pair
  return share === STRAIGHT
    ? position
    : place < 1
      ? pair + place * first
      // Added up from the start of the pair, so that rounding cannot change the order.
      : pair + (first + (place - 1) * (PAIR - first))
}

/**
 * The position that {@link swing} plays at a moment: its way back.
 *
 * Look up what to play at the result of this, and the pattern itself needs no swing.
 *
 * @remarks
 *   pair = 2 × ⌊position / 2⌋, place = position − pair
 *
 *   place < 2 × share: pair + place / (2 × share)
 *
 *   place ≥ 2 × share: pair + 1 + (place − 2 × share) / (2 × (1 − share))
 *
 * - The moment {@link swing} gives for a whole step leads back to exactly that step, as long as positions that far from
 *   0 can tell the steps apart.
 * - The others are those of {@link swing}.
 *
 * @param position - Position in steps, with swing, also below 0
 * @param share - The part of a pair that its first step takes, above 0 and below 1
 * @returns Position in steps, without swing
 *
 * @example
 * [0, 0.75, 1.5, 1.75].map(moment => unswing(moment, 0.75)) // [0, 0.5, 1, 1.5]
 */
export const unswing = (position: number, share: number): number => {
  const first = firstLength(share)
  const pair = pairStart(position)
  // The moment that `swing` gives for the odd step, rounded like there.
  const odd = pair + first
  return share === STRAIGHT
    ? position
    : position < odd
      ? pair + (position - pair) / first
      : pair + (1 + (position - odd) / (PAIR - first))
}

// ── Loops ────────────────────────────────────────────────────────────────────

/**
 * The position inside a loop, when time goes on and the loop repeats, before its start too.
 *
 * For the number of the round, use {@link barAndBeat} with `position - start` and the length.
 *
 * @remarks
 *   start + (position − start) mod length
 *
 * - A position inside the loop stays the same, to the last bit.
 * - A tiny step before the end that is rounded onto it belongs to the next round, and gives the start.
 * - A length of 0 or less, or anything that is not a number or has no end: `NaN`.
 *
 * @param position - Position since the start of time, in any unit, also below 0
 * @param start - Where the loop starts, in the same unit
 * @param length - Length of the loop in the same unit, above 0. It does not have to be whole
 * @returns `start ≤ place < start + length`
 *
 * @example
 * [4, 11.5, 12, 21].map(beat => loopPosition(beat, 4, 8)) // [4, 11.5, 4, 5]
 */
export const loopPosition = (position: number, start: number, length: number): number => {
  const size = length > 0 && Number.isFinite(length) ? length : NaN
  const end = start + size
  // Each on its own first: the difference of two huge numbers is rounded.
  const place = remainder(position, size) - remainder(start, size)
  const looped = start <= position && position < end ? position : start + remainder(place, size)
  // Adding 0 turns -0 into 0.
  return (looped >= end ? start : looped) + 0
}
