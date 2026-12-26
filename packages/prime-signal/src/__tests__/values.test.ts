import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import * as signal from '../index'

const FUNCTIONS: Functions = {
  smoothdamp: signal.smoothdamp,
  'spring, 0.3': (at, velocity, to, stiffness, damping) => signal.spring(at, velocity, to, stiffness, damping, 0.3),
  low_pass: signal.lowPass,
  high_pass: signal.highPass,
  deadzone: signal.deadzone,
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
