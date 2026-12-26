import { describe, expect, it } from 'vitest'
import { ADSR_IDLE, adsrCurveStep, adsrStep, expCurve, glide, type AdsrState } from '../index'

const PARAMS = { attack: 0.1, decay: 0.2, sustain: 0.4, release: 0.1 }
const SHARES = Array.from({ length: 101 }, (_, n) => n / 100)

/** 400 steps held and 200 let go, a thousandth of a second each. */
const envelope = (step: (state: AdsrState, gate: boolean) => [number, AdsrState]): readonly number[] =>
  Array.from({ length: 600 }, (_, n) => n < 400)
    .reduce<Readonly<{ state: AdsrState; found: readonly number[] }>>(({ state, found }, gate) => {
      const [value, next] = step(state, gate)
      return { state: next, found: [...found, value] }
    }, { state: ADSR_IDLE, found: [] }).found

const curved = (bend: number): readonly number[] => envelope((state, gate) => adsrCurveStep(state, PARAMS, bend, gate, 0.001))

it('the examples in the documentation are right', () => {
  const params = { attack: 0, decay: 0.1, sustain: 0, release: 0.1 }
  const [value] = Array.from({ length: 51 }).reduce<[number, AdsrState]>(
    ([, state]) => adsrCurveStep(state, params, 5, true, 0.001),
    [0, ADSR_IDLE],
  )
  expect(value).toBeCloseTo(0.076, 3)
  expect(expCurve(0.5, 0)).toBe(0.5)
  expect(expCurve(0.1, 7)).toBeCloseTo(0.504, 3)
  expect(glide(110, 440, 0.5)).toBeCloseTo(220, 9)
})

describe('expCurve', () => {
  it('runs from nothing to all, only up, and never below a straight line', () => {
    ;[0, 1e-9, 0.5, 3, 7, 40].forEach(bend => {
      const curve = SHARES.map(t => expCurve(t, bend))
      expect([curve[0], curve[100]]).toEqual([0, 1])
      expect(curve.filter((y, n) => y < SHARES[n]! - 1e-9 || y < (curve[n - 1] ?? 0))).toEqual([])
    })
  })

  it('stops at both ends, and a bend below 0 is a straight line', () => {
    expect([expCurve(-1, 3), expCurve(2, 3), expCurve(-1, 0), expCurve(2, 0)]).toEqual([0, 1, 0, 1])
    expect(expCurve(0.3, -4)).toBe(0.3)
  })

  it('a very small bend does not lose its digits', () => {
    expect(expCurve(0.3, 1e-12)).toBeCloseTo(0.3, 11)
  })
})

describe('glide', () => {
  it('moves by equal intervals in equal times', () => {
    expect([0, 0.25, 0.5, 0.75, 1].map(t => Math.round(glide(100, 1_600, t) * 1e6) / 1e6)).toEqual([100, 200, 400, 800, 1_600])
    expect(glide(400, 100, 0.5)).toBeCloseTo(200, 9)
  })

  it('stops at both ends', () => {
    expect([glide(100, 200, -3), glide(100, 200, 9)]).toEqual([100, 200])
  })

  it('the way back is the same way', () => {
    expect(SHARES.filter(t => Math.abs(glide(55, 880, t) / glide(880, 55, 1 - t) - 1) > 1e-12)).toEqual([])
  })

  it('from or to nothing stays above 0', () => {
    expect([glide(0, 100, 0), glide(100, 0, 1), glide(-50, -50, 0.5)]).toEqual([1e-3, 1e-3, 1e-3])
  })
})

describe('adsrCurveStep', () => {
  it('without bend is adsrStep', () => {
    expect(curved(0)).toEqual(envelope((state, gate) => adsrStep(state, PARAMS, gate, 0.001)))
  })

  it('a bend lowers the falls and leaves the attack, the level and the times alone', () => {
    const [bent, plain] = [curved(5), curved(0)]
    expect(bent.slice(0, 100)).toEqual(plain.slice(0, 100))
    expect(bent.slice(300, 400)).toEqual(plain.slice(300, 400))
    expect(bent.slice(501)).toEqual(plain.slice(501))
    const falling = [...Array.from({ length: 197 }, (_, n) => n + 101), ...Array.from({ length: 96 }, (_, n) => n + 402)]
    expect(falling.filter(n => !(bent[n]! < plain[n]! && bent[n]! >= bent[n + 1]!))).toEqual([])
  })

  it('a note during the release starts its attack from the beginning', () => {
    const [, releasing] = adsrCurveStep({ stage: 'release', value: 0.4, elapsed: 0.05 }, PARAMS, 5, false, 0.001)
    expect(adsrCurveStep(releasing, PARAMS, 5, true, 0.001)).toEqual(adsrCurveStep(ADSR_IDLE, PARAMS, 5, true, 0.001))
  })
})
