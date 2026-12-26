import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import * as interp from '../index'

const FUNCTIONS: Functions = {
  ease_in_back: interp.easeInBack,
  ease_in_bounce: interp.easeInBounce,
  ease_in_circ: interp.easeInCirc,
  ease_in_cubic: interp.easeInCubic,
  ease_in_elastic: interp.easeInElastic,
  ease_in_expo: interp.easeInExpo,
  ease_in_out_bounce: interp.easeInOutBounce,
  ease_in_out_circ: interp.easeInOutCirc,
  ease_in_out_cubic: interp.easeInOutCubic,
  ease_in_out_elastic: interp.easeInOutElastic,
  ease_in_out_expo: interp.easeInOutExpo,
  ease_in_out_quad: interp.easeInOutQuad,
  ease_in_out_quart: interp.easeInOutQuart,
  ease_in_out_quint: interp.easeInOutQuint,
  ease_in_out_sine: interp.easeInOutSine,
  ease_in_quad: interp.easeInQuad,
  ease_in_quart: interp.easeInQuart,
  ease_in_quint: interp.easeInQuint,
  ease_in_sine: interp.easeInSine,
  ease_out_back: interp.easeOutBack,
  ease_out_bounce: interp.easeOutBounce,
  ease_out_circ: interp.easeOutCirc,
  ease_out_cubic: interp.easeOutCubic,
  ease_out_elastic: interp.easeOutElastic,
  ease_out_expo: interp.easeOutExpo,
  ease_out_quad: interp.easeOutQuad,
  ease_out_quart: interp.easeOutQuart,
  ease_out_quint: interp.easeOutQuint,
  ease_out_sine: interp.easeOutSine,
  inv_lerp: interp.invLerp,
  lerp: interp.lerp,
  lerp_clamped: interp.lerpClamped,
  pingpong: interp.pingpong,
  remap: interp.remap,
  repeat: interp.repeat,
  smootherstep: interp.smootherstep,
  smoothstep: interp.smoothstep,
}

const values = stored('prime-interp')

describe('the values of the Rust crate', () => {
  it('has every function of the file', () => {
    expect(Object.keys(FUNCTIONS).sort()).toEqual(values.names)
  })

  it.each(values.names)('%s', (name) => {
    expect(values.differences(FUNCTIONS, name)).toEqual([])
  })
})
