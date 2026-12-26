import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import * as diffusion from '../index'

const FUNCTIONS: Functions = {
  ou_step: diffusion.ouStep,
  gbm_step: diffusion.gbmStep,
  'ou_step_seeded, 1.5, 0.7, 0.4, 0.1': (x, seed) => diffusion.ouStepSeeded(x, 1.5, 0.7, 0.4, 0.1, seed)[0],
  'gbm_step_seeded, 0.3, 0.4, 0.1': (x, seed) => diffusion.gbmStepSeeded(x, 0.3, 0.4, 0.1, seed)[0],
}

const values = stored('prime-diffusion')

describe('the values of the Rust crate', () => {
  it('has every function of the file', () => {
    expect(Object.keys(FUNCTIONS).sort()).toEqual(values.names)
  })

  it.each(values.names)('%s', (name) => {
    expect(values.differences(FUNCTIONS, name)).toEqual([])
  })
})
