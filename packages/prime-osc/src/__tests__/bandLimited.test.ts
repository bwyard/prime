import { describe, expect, it } from 'vitest'
import { lfoSawtooth, lfoSquare, lfoTriangle, pulseStep, sawStep, triangleStep } from '../index'

const RATE = 48_000

/** The same numbers on every run, spread evenly over the range. */
const spread = (low: number, high: number, step: number): readonly number[] =>
  Array.from({ length: 4_000 }, (_, n) => low + (((n + 1) * step) % 1) * (high - low))

const PHASES = spread(0, 1, Math.SQRT2)
const PITCHES = spread(20, 5_000, Math.sqrt(3))
const WIDTHS = spread(0.25, 0.75, Math.sqrt(5))

/** The phases at which a rule does not hold. */
const broken = (rule: (phase: number, freq: number, width: number) => boolean): readonly number[] =>
  PHASES.filter((phase, n) => !rule(phase, PITCHES[n]!, WIDTHS[n]!))

const isNear = (corner: number, phase: number, freq: number): boolean => {
  const distance = Math.abs(phase - corner)
  return Math.min(distance, 1 - distance) < freq / RATE * 2.01
}

it('the examples in the documentation are right', () => {
  const [saw, pulse, triangle] = [sawStep(0.25, 480, RATE), pulseStep(0.25, 480, RATE, 0.5), triangleStep(0.115, 480, RATE)]
  expect(saw[0]).toBeCloseTo(-0.48, 10)
  expect(saw[1]).toBeCloseTo(0.26, 10)
  expect(pulse[0]).toBe(1)
  expect(triangle[0]).toBeCloseTo(0.5, 10)
  expect(triangle[1]).toBeCloseTo(0.125, 10)
})

describe('rules for every phase and pitch', () => {
  it('away from its edges a wave is the plain one', () => {
    expect(broken((phase, freq, width) => {
      const [saw, next] = sawStep(phase, freq, RATE)
      const [pulse] = pulseStep(phase, freq, RATE, width)
      const [triangle] = triangleStep(phase, freq, RATE)
      return (isNear(0, next, freq) || Math.abs(saw - lfoSawtooth(next)) < 1e-12)
        && (isNear(0, next, freq) || isNear(width, next, freq) || pulse === lfoSquare(next, width))
        && (isNear(0.25, next, freq) || isNear(0.75, next, freq) || Math.abs(triangle - lfoTriangle(next)) < 1e-12)
    })).toEqual([])
  })

  it('a wave stays between -1 and 1, and its phase between 0 and 1', () => {
    expect(broken((phase, freq, width) =>
      [sawStep(phase, freq, RATE), pulseStep(phase, freq, RATE, width), triangleStep(phase, freq, RATE)]
        .every(([y, next]) => Math.abs(y) <= 1 + 1e-9 && next >= 0 && next < 1))).toEqual([])
  })

  it('a jump becomes a smooth curve: half a sample apart is never a whole jump apart', () => {
    expect(broken((phase, freq) => {
      const [here] = sawStep(phase, freq, RATE)
      const [there] = sawStep(phase + freq / RATE / 2, freq, RATE)
      return Math.abs(here - there) < 0.9
    })).toEqual([])
  })
})

describe('at the edges', () => {
  it('a saw is halfway when it jumps', () => {
    expect(sawStep(0.9, 10, 100)[0]).toBeCloseTo(0, 10)
  })

  it('a pulse is halfway when it rises and when it falls', () => {
    expect(pulseStep(0.9, 10, 100, 0.5)[0]).toBeCloseTo(0, 10)
    expect(pulseStep(0.4, 10, 100, 0.5)[0]).toBeCloseTo(0, 10)
  })

  it('a triangle is rounded at its corner by 7/15 of a sample of slope', () => {
    expect(triangleStep(0.15, 10, 100)[0]).toBeCloseTo(1 - 4 * 0.1 * 7 / 15, 10)
    expect(triangleStep(0.65, 10, 100)[0]).toBeCloseTo(-1 + 4 * 0.1 * 7 / 15, 10)
  })
})

describe('settings outside the usual range', () => {
  const waves = [sawStep, triangleStep, (phase: number, freq: number, rate: number) => pulseStep(phase, freq, rate, 0.5)]

  it('a pitch below 0 counts as 0, and one above half the sample rate as half', () => {
    waves.forEach(wave => {
      expect(wave(0.3, -50, 100)).toEqual(wave(0.3, 0, 100))
      expect(wave(0.3, 0, 100)[1]).toBe(0.3)
      expect(wave(0.3, 90, 100)).toEqual(wave(0.3, 50, 100))
    })
  })

  it('a width outside its range is the nearest one inside', () => {
    expect(pulseStep(0.3, 1, 100, -1)).toEqual(pulseStep(0.3, 1, 100, 0.001))
    expect(pulseStep(0.3, 1, 100, 2)).toEqual(pulseStep(0.3, 1, 100, 0.999))
  })

  it('a phase that is many turns off, also below 0, keeps its sign like in Rust', () => {
    expect(sawStep(-1, 0, 100)[1]).toBe(0)
    expect(sawStep(-2.75, 0, 100)[1]).toBe(-0.75)
    expect(sawStep(3.25, 0, 100)[1]).toBe(0.25)
  })
})
