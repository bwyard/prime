import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import * as splines from '../index'

type Place = [number, number, number]
type Turn = [number, number, number, number]

const A: Place = [-2, 1, 0.5]
const B: Place = [0.5, 3, -1.5]
const C: Place = [3, -2.5, 2]
const D: Place = [4.5, 0.5, -0.5]

const TURN: Turn = [0.1, 0.5, -0.1, 0.8544004]

const FUNCTIONS: Functions = {
  bezier_quadratic: splines.bezierQuadratic,
  bezier_cubic: splines.bezierCubic,
  hermite: splines.hermite,
  catmull_rom: splines.catmullRom,
  b_spline_cubic: splines.bSplineCubic,
  bezier_quadratic_3d: (t) => splines.bezierQuadratic3d(t, A, B, C),
  bezier_cubic_3d: (t) => splines.bezierCubic3d(t, A, B, C, D),
  hermite_3d: (t) => splines.hermite3d(t, A, B, C, D),
  catmull_rom_3d: (t) => splines.catmullRom3d(t, A, B, C, D),
  b_spline_cubic_3d: (t) => splines.bSplineCubic3d(t, A, B, C, D),
  'slerp, far': (t) => splines.slerp(t, TURN, [0.7, -0.1, 0.5, 0.5]),
  'slerp, opposite': (t) => splines.slerp(t, TURN, [-0.5, -0.5, 0.5, -0.5]),
  'slerp, near': (t) => splines.slerp(t, TURN, [0.12, 0.49, -0.11, 0.8563878]),
  'bezier_cubic_arc_length, 20': (a, b, c, d) => splines.bezierCubicArcLength(a, b, c, d, 20),
  'bezier_cubic_arc_length_3d, 20': (x, y, z) => splines.bezierCubicArcLength3d(A, B, [x, y, z], D, 20),
  'bezier_cubic_t_at_length, 20, 18': (length) => splines.bezierCubicTAtLength(-2, 5, -3, 4, length, 20, 18),
  'bezier_cubic_t_at_length_3d, 20, 18': (length) => splines.bezierCubicTAtLength3d(A, B, C, D, length, 20, 18),
}

const values = stored('prime-splines')

describe('the values of the Rust crate', () => {
  it('has every function of the file', () => {
    expect(Object.keys(FUNCTIONS).sort()).toEqual(values.names)
  })

  it.each(values.names)('%s', (name) => {
    expect(values.differences(FUNCTIONS, name)).toEqual([])
  })
})
