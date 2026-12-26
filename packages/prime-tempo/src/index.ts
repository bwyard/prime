/**
 * prime-tempo — Musical time: beats, seconds, samples, ticks and bars.
 *
 * - A beat is what the tempo counts: at 120 BPM a beat lasts half a second.
 * - Beats, bars, samples and ticks count from 0. All of them can be below 0, for a count-in.
 * - Nothing is rounded unless the name says so, because only the caller knows which side to round to.
 * - Rust uses `f64` here, which is what a JavaScript number is, so every result is the same to the last bit.
 * - A tempo, sample rate, bar length or tick count of 0 or less has no meaning, and gives a result without meaning.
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
 * A zero can be `-0`, as in Rust. `===` sees no difference, `Object.is` does.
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
  return [Math.round((beats - beat) / beatsPerBar), beat]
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
