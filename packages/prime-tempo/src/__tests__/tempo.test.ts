import { describe, expect, it } from 'vitest'
import {
  barAndBeat,
  beatsAt,
  beatsToNearestTick,
  beatsToSamples,
  beatsToSeconds,
  beatsToTicks,
  samplesPerBeat,
  samplesToBeats,
  secondsToBeats,
  ticksToBeats,
} from '../index'

/** About a day of music at a normal tempo, on both sides of the start. */
const FAR = 200_000

/** The same numbers on every run, spread evenly over the range. */
const spread = (low: number, high: number, step: number): readonly number[] =>
  Array.from({ length: 2_000 }, (_, n) => low + (((n + 1) * step) % 1) * (high - low))

const BEATS = spread(-FAR, FAR, Math.SQRT2)
const TEMPOS = spread(1, 1_000, Math.sqrt(3))
const RATES = spread(8_000, 192_000, Math.sqrt(5))
const LENGTHS = spread(0.25, 64, Math.sqrt(7))

const isClose = (a: number, b: number): boolean => Math.abs(a - b) <= 1e-12 * Math.max(1, Math.abs(a), Math.abs(b))

/** The places at which a rule does not hold. */
const broken = (rule: (beats: number, n: number) => boolean): readonly number[] => BEATS.filter((beats, n) => !rule(beats, n))

it('the examples in the documentation are right', () => {
  expect(beatsToSeconds(4, 120)).toBe(2)
  expect(secondsToBeats(2, 120)).toBe(4)
  expect(samplesPerBeat(120, 48_000)).toBe(24_000)
  expect(beatsToSamples(1.5, 120, 48_000)).toBe(36_000)
  expect(samplesToBeats(36_000, 120, 48_000)).toBe(1.5)
  expect(beatsToTicks(-0.5, 960)).toBe(-480)
  expect([beatsToNearestTick(1 / 3, 100), beatsToNearestTick(0.5, 1), beatsToNearestTick(-0.5, 1)]).toEqual([33, 1, 0])
  expect(ticksToBeats(1_440, 960)).toBe(1.5)
  expect([barAndBeat(9.5, 4), barAndBeat(-1, 4)]).toEqual([[2, 1.5], [-1, 3]])
  expect([beatsAt(2, 1.5, 4), beatsAt(-1, 3, 4)]).toEqual([9.5, -1])
  expect(beatsToSamples(2, 120, 48_000)).toBe(48_000)
  expect([6_000, 12_000].map(samples => Math.ceil(beatsToTicks(samplesToBeats(samples, 120, 48_000), 24)))).toEqual([6, 12])
})

describe('values worked out by hand', () => {
  it('a beat lasts as long as the tempo says', () => {
    expect([60, 90, 120, 174].map(bpm => beatsToSeconds(1, bpm))).toEqual([1, 60 / 90, 0.5, 60 / 174])
  })

  it('a beat that is no whole number of samples is not rounded', () => {
    expect(isClose(samplesPerBeat(174, 44_100), 441_000 / 29)).toBe(true)
    expect(isClose(beatsToSamples(174 * 60, 174, 44_100), 44_100 * 3_600)).toBe(true)
  })

  it('ticks are not rounded unless asked', () => {
    expect(beatsToTicks(1 / 3, 100)).toBeCloseTo(33.33333, 4)
  })

  it('halfway between two ticks is the later one, also below 0', () => {
    expect([-1.5, -0.5, 0.5, 2.5].map(beats => beatsToNearestTick(beats, 1))).toEqual([-1, 0, 1, 3])
  })

  it('just below a half goes down', () => {
    expect(beatsToNearestTick(0.49999999999999994, 1)).toBe(0)
    expect(beatsToNearestTick(-0.5000000000000001, 1)).toBe(-1)
  })

  it('a count-in lies before the first bar', () => {
    expect([-3, -0.5, 0, 3.5, 4].map(beats => barAndBeat(beats, 4))).toEqual([[-1, 1], [-1, 3.5], [0, 0], [0, 3.5], [1, 0]])
  })

  it('a bar can have any length', () => {
    expect(barAndBeat(7, 3)).toEqual([2, 1])
    expect(barAndBeat(8, 3.5)).toEqual([2, 1])
    expect(barAndBeat(-1, 3.5)).toEqual([-1, 2.5])
  })

  it('a moment too close to the bar line to tell apart belongs to the next bar', () => {
    expect(barAndBeat(-1e-20, 4)).toEqual([-0, 0])
  })

  it('a zero has the sign it has in Rust', () => {
    expect(barAndBeat(-4, 4)).toEqual([-1, -0])
    expect(barAndBeat(-0, 4)).toEqual([0, -0])
    expect(beatsToNearestTick(-0.5, 1)).toBe(0)
    expect(beatsToNearestTick(-0, 1)).toBe(-0)
  })
})

describe('rules for every tempo and position', () => {
  it('seconds and samples lead back to the same beats, and agree', () => {
    expect(broken((beats, n) => {
      const [bpm, rate] = [TEMPOS[n]!, RATES[n]!]
      return isClose(secondsToBeats(beatsToSeconds(beats, bpm), bpm), beats)
        && isClose(samplesToBeats(beatsToSamples(beats, bpm, rate), bpm, rate), beats)
        && isClose(beatsToSamples(beats, bpm, rate), beatsToSeconds(beats, bpm) * rate)
    })).toEqual([])
  })

  it('a whole tick survives the way there and back', () => {
    expect(broken((beats, n) => {
      const [tick, perBeat] = [Math.round(beats * 1_000), Math.ceil(TEMPOS[n]!)]
      return beatsToNearestTick(ticksToBeats(tick, perBeat), perBeat) === tick
    })).toEqual([])
  })

  it('the nearest tick is whole and at most half a tick away', () => {
    expect(broken((beats, n) => {
      const tick = beatsToNearestTick(beats, TEMPOS[n]!)
      return Number.isInteger(tick) && Math.abs(tick - beatsToTicks(beats, TEMPOS[n]!)) <= 0.5
    })).toEqual([])
  })

  it('a bar is whole, a beat lies inside it, and together they lead back', () => {
    expect(broken((beats, n) => {
      const [bar, beat] = barAndBeat(beats, LENGTHS[n]!)
      return Number.isInteger(bar) && beat >= 0 && beat < LENGTHS[n]! && isClose(beatsAt(bar, beat, LENGTHS[n]!), beats)
    })).toEqual([])
  })
})
