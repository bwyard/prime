import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import * as signal from '../index'

/** Every eighth of the last sixteen samples of a pulse wave after the filter. */
const filtered = (pitch: number, cutoff: number, q: number): readonly number[] =>
  Array.from({ length: 64 }, (_, n) => (n * pitch * 0.25) % 1 < 0.5 ? 1 : -1)
    .reduce<Readonly<{ state: signal.SvfState; found: readonly (readonly number[])[] }>>(({ state, found }, input) => {
      const [out, next] = signal.svfStep(state, input, cutoff * 10_000 + 20, q * 8 + 0.5, 48_000)
      return { state: next, found: [...found, [out.low, out.band, out.high]] }
    }, { state: signal.SVF_REST, found: [] })
    .found.filter((_, n) => n === 48 || n === 56).flat()

/** A click, and then the ladder ringing by itself. */
const sung = (cutoff: number, resonance: number): readonly number[] =>
  Array.from({ length: 64 }, (_, n) => n === 0 ? 1 : 0)
    .reduce<Readonly<{ state: signal.LadderState; found: readonly (readonly number[])[] }>>(({ state, found }, input) => {
      const [out, next] = signal.ladderStep(state, input, cutoff * 10_000 + 20, resonance * 1.25, 48_000)
      return { state: next, found: [...found, [out.low12, out.low24]] }
    }, { state: signal.LADDER_REST, found: [] })
    .found.filter((_, n) => n >= 48 && n % 8 === 0).flat()

const FUNCTIONS: Functions = {
  smoothdamp: signal.smoothdamp,
  'spring, 0.3': (at, velocity, to, stiffness, damping) => signal.spring(at, velocity, to, stiffness, damping, 0.3),
  low_pass: signal.lowPass,
  high_pass: signal.highPass,
  deadzone: signal.deadzone,
  'svf_step, 100': (band, low, input, cutoff, q) => {
    const [out, next] = signal.svfStep({ band, low }, input, cutoff * 60, q * 4, 100)
    return [out.low, out.band, out.high, next.band, next.low]
  },
  'svf_step, 48000': filtered,
  'ladder_tuning, 100': (cutoff, resonance) => {
    const { pass, hold, feedback, share } = signal.ladderTuning(cutoff * 60, resonance * 1.5, 100)
    return [pass, hold, feedback, share]
  },
  low_pass_coefficient: signal.lowPassCoefficient,
  low_pass_step: signal.lowPassStep,
  'ladder_step, 100': (s1, s2, s4, input, cutoff, resonance) => {
    const [out, next] = signal.ladderStep({ stages: [s1, s2, 0.25, s4] }, input * 4, cutoff * 60, resonance * 1.5, 100)
    return [out.low12, out.low24, ...next.stages]
  },
  'ladder_step, 48000': sung,
  delay_read: (a, b, c, d, e, delay) => signal.delayRead([a, b, c, d, e, 0.5], 7, delay * 5),
  fold_step: (previous, input) => signal.foldStep(previous * 4, input * 4),
  soft_limit: signal.softLimit,
}

const values = stored('prime-signal')

describe('the values of the Rust crate', () => {
  it('has every function of the file', () => {
    expect(Object.keys(FUNCTIONS).sort()).toEqual(values.names)
  })

  it.each(values.names)('%s', (name) => {
    expect(values.differences(FUNCTIONS, name)).toEqual([])
  })
})
