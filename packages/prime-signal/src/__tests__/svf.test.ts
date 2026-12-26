import { describe, expect, it } from 'vitest'
import { SVF_REST, svfStep, type SvfOutput, type SvfState } from '../index'

const RATE = 48_000

/** Level of a sine after the filter has settled, relative to the input. */
const gain = (hz: number, cutoff: number, q: number, pick: (out: SvfOutput) => number): number => {
  const { power } = Array.from({ length: RATE }, (_, n) => n).reduce(({ state, power }, n) => {
    const [out, next] = svfStep(state, Math.sin(2 * Math.PI * hz * n / RATE), cutoff, q, RATE)
    return { state: next, power: n < RATE / 2 ? 0 : power + pick(out) ** 2 }
  }, { state: SVF_REST, power: 0 })
  return Math.sqrt(4 * power / RATE)
}

const db = (level: number): number => 20 * Math.log10(level)

it('the example in the documentation is right', () => {
  const [out] = Array.from({ length: 4_800 }).reduce<[SvfOutput, SvfState]>(
    ([, state]) => svfStep(state, 1, 200, 0.7, RATE),
    [{ low: 0, band: 0, high: 0 }, SVF_REST],
  )
  expect(out.low).toBeCloseTo(1, 3)
  expect(out.high).toBeCloseTo(0, 3)
})

describe('svfStep', () => {
  it('the low-pass keeps lows and falls 12 dB per octave', () => {
    const low = (hz: number) => db(gain(hz, 1_000, Math.SQRT1_2, out => out.low))
    expect(low(100)).toBeCloseTo(0, 1)
    expect(low(1_000)).toBeCloseTo(-3, 1)
    expect(Math.abs(low(4_000) - low(2_000) + 12)).toBeLessThan(1)
  })

  it('the high-pass mirrors it', () => {
    const high = (hz: number) => db(gain(hz, 1_000, Math.SQRT1_2, out => out.high))
    expect(high(8_000)).toBeCloseTo(0, 1)
    expect(high(1_000)).toBeCloseTo(-3, 1)
    expect(high(100)).toBeLessThan(-39)
  })

  it('resonance lifts the cutoff by q', () => {
    ;[1, 4, 12].forEach(q => expect(Math.abs(gain(1_000, 1_000, q, out => out.low) / q - 1)).toBeLessThan(0.02))
  })

  it('the outputs add back up to the input', () => {
    const off = Array.from({ length: 1_000 }, (_, n) => {
      const [a, b, c] = [Math.SQRT2, Math.sqrt(3), Math.sqrt(5)].map(step => (n * step) % 1) as [number, number, number]
      const [input, q] = [2 * a - 1, 0.1 + 10 * b]
      const [{ low, band, high }] = svfStep({ band: b - 0.5, low: c - 0.5 }, input, 20_000 * c, q, RATE)
      return Math.abs(low + band / q + high - input)
    })
    expect(Math.max(...off)).toBeLessThan(1e-12)
  })

  it('settings outside their range are the nearest ones inside', () => {
    const state = { band: 0.2, low: -0.4 }
    expect(svfStep(state, 1, -10, 1, RATE)).toEqual(svfStep(state, 1, 1, 1, RATE))
    expect(svfStep(state, 1, 90_000, 1, RATE)).toEqual(svfStep(state, 1, 0.49 * RATE, 1, RATE))
    expect(svfStep(state, 1, 1_000, -5, RATE)).toEqual(svfStep(state, 1, 1_000, 0.01, RATE))
  })

  it('silence in gives silence out', () => {
    expect(svfStep(SVF_REST, 0, 1_000, 1, RATE)).toEqual([{ low: 0, band: 0, high: 0 }, SVF_REST])
  })
})
