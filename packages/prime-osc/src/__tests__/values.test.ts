import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import * as osc from '../index'

/** Ten steps of a tenth of a second: six held and four let go. */
const envelope = (attack: number, decay: number, sustain: number, release: number): readonly number[] =>
  Array.from({ length: 10 }, (_, n) => n < 6).reduce<Readonly<{ state: osc.AdsrState; found: readonly number[] }>>(({ state, found }, gate) => {
    const [value, next] = osc.adsrStep(state, { attack, decay, sustain, release }, gate, 0.1)
    return { state: next, found: [...found, value, next.elapsed] }
  }, { state: osc.ADSR_IDLE, found: [] }).found

const FUNCTIONS: Functions = {
  lfo_sine: osc.lfoSine,
  lfo_triangle: osc.lfoTriangle,
  lfo_sawtooth: osc.lfoSawtooth,
  lfo_cosine: osc.lfoCosine,
  'osc_step, 100': (phase, freq) => osc.oscStep(phase, freq * 40, 100, osc.lfoSine),
  'adsr_step, 0.1': envelope,
}

const values = stored('prime-osc')

describe('the values of the Rust crate', () => {
  it('has every function of the file', () => {
    expect(Object.keys(FUNCTIONS).sort()).toEqual(values.names)
  })

  it.each(values.names)('%s', (name) => {
    expect(values.differences(FUNCTIONS, name)).toEqual([])
  })
})
