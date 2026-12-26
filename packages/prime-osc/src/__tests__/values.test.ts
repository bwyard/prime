import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import * as osc from '../index'

/** Ten steps of a tenth of a second: six held and four let go. */
const envelope = (
  params: osc.AdsrParams,
  step: (state: osc.AdsrState, params: osc.AdsrParams, gate: boolean) => [number, osc.AdsrState],
): readonly number[] =>
  Array.from({ length: 10 }, (_, n) => n < 6).reduce<Readonly<{ state: osc.AdsrState; found: readonly number[] }>>(({ state, found }, gate) => {
    const [value, next] = step(state, params, gate)
    return { state: next, found: [...found, value, next.elapsed] }
  }, { state: osc.ADSR_IDLE, found: [] }).found

/** Six steps held, some let go, and three after it was started again. */
const restarted = (attack: number, decay: number, sustain: number, release: number, bend: number, letGo: number): readonly number[] => {
  const params = { attack, decay, sustain, release }
  const step = (state: osc.AdsrState, gate: boolean) => osc.adsrCurveStep(state, params, bend * 14, gate, 0.1)
  const before = Array.from({ length: letGo < 0.25 ? 7 : 9 }, (_, n) => n < 6).reduce((state, gate) => step(state, gate)[1], osc.ADSR_IDLE)
  const start = osc.adsrRestart(before, params, bend * 14)
  const [first, second] = step(start, true)
  const [next, third] = step(second, true)
  return [start.value, start.elapsed, first, next, step(third, true)[0]]
}

const FUNCTIONS: Functions = {
  lfo_sine: osc.lfoSine,
  lfo_triangle: osc.lfoTriangle,
  lfo_sawtooth: osc.lfoSawtooth,
  lfo_cosine: osc.lfoCosine,
  'osc_step, 100': (phase, freq) => osc.oscStep(phase, freq * 40, 100, osc.lfoSine),
  'adsr_step, 0.1': (attack, decay, sustain, release) => envelope({ attack, decay, sustain, release }, (state, params, gate) => osc.adsrStep(state, params, gate, 0.1)),
  'adsr_curve_step, 0.1': (attack, decay, sustain, release, bend) => envelope({ attack, decay, sustain, release }, (state, params, gate) => osc.adsrCurveStep(state, params, bend * 14, gate, 0.1)),
  'adsr_restart, 0.1': restarted,
  'saw_step, 100': (phase, freq) => osc.sawStep(phase, freq * 60 - 5, 100),
  'pulse_step, 100': (phase, freq, width) => osc.pulseStep(phase, freq * 60 - 5, 100, width),
  'triangle_step, 100': (phase, freq) => osc.triangleStep(phase, freq * 60 - 5, 100),
  'sync_saw_step, 100': (phase, freq, ratio) => osc.syncSawStep(phase, freq * 60 - 5, ratio * 8, 100),
  jump_rounding: (phase, at, height, step) => osc.jumpRounding(phase, at, height * 4 - 2, step * 0.5 - 0.05),
  'sync_pulse_step, 100': (phase, freq, ratio, width) => osc.syncPulseStep(phase, freq * 60 - 5, ratio * 8, 100, width),
  note_to_freq: (note) => osc.noteToFreq(note * 100),
  freq_to_note: (freq) => osc.freqToNote(freq * 1_000),
  exp_curve: osc.expCurve,
  'exp_curve, 10': (t, bend) => osc.expCurve(t, bend * 10),
  glide: (from, to, t) => osc.glide(from * 1_000, to * 1_000, t),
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
