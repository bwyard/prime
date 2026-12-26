import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import * as sdf from '../index'

const FUNCTIONS: Functions = {
  circle: (px, py, x, y, r) => sdf.circle([px, py], [x, y], r),
  box_2d: (px, py, x, y, w, h) => sdf.box2d([px, py], [x, y], [w, h]),
  rounded_box: (px, py, x, y, w, h, r) => sdf.roundedBox([px, py], [x, y], [w, h], r),
  capsule_2d: (px, py, ax, ay, bx, by, r) => sdf.capsule2d([px, py], [ax, ay], [bx, by], r),
  line_segment: (px, py, ax, ay, bx, by, r) => sdf.lineSegment([px, py], [ax, ay], [bx, by], r),
  triangle: (px, py, ax, ay, bx, by, cx, cy) => sdf.triangle([px, py], [ax, ay], [bx, by], [cx, cy]),
  ring: (px, py, x, y, outer, inner) => sdf.ring([px, py], [x, y], outer, inner),
  sphere: (px, py, pz, x, y, z, r) => sdf.sphere([px, py, pz], [x, y, z], r),
  box_3d: (px, py, pz, x, y, z, w, h, d) => sdf.box3d([px, py, pz], [x, y, z], [w, h, d]),
  capsule_3d: (px, py, pz, ax, ay, az, bx, by, bz, r) => sdf.capsule3d([px, py, pz], [ax, ay, az], [bx, by, bz], r),
  cylinder: (px, py, pz, x, y, z, height, r) => sdf.cylinder([px, py, pz], [x, y, z], height, r),
  torus: (px, py, pz, x, y, z, major, minor) => sdf.torus([px, py, pz], [x, y, z], major, minor),
  plane: (px, py, pz, x, y, z, offset) => sdf.plane([px, py, pz], [x, y, z], offset),
  union: sdf.union,
  intersection: sdf.intersection,
  subtract: sdf.subtract,
  xor: sdf.xor,
  smooth_union: sdf.smoothUnion,
  smooth_intersection: sdf.smoothIntersection,
  smooth_subtract: sdf.smoothSubtract,
  translate: (px, py, x, y) => sdf.translate([px, py], [x, y]),
  rotate_2d: (px, py, angle) => sdf.rotate2d([px, py], angle),
  scale: (px, py, factor) => sdf.scale2d([px, py], factor),
  repeat: (px, py, x, y) => sdf.repeat2d([px, py], [x, y]),
  mirror_x: (px, py) => sdf.mirrorX([px, py]),
  mirror_y: (px, py) => sdf.mirrorY([px, py]),
  elongate: (px, py, x, y) => sdf.elongate([px, py], [x, y]),
}

const values = stored('prime-sdf')

describe('the values of the Rust crate', () => {
  it('has every function of the file', () => {
    expect(Object.keys(FUNCTIONS).sort()).toEqual(values.names)
  })

  it.each(values.names)('%s', (name) => {
    expect(values.differences(FUNCTIONS, name)).toEqual([])
  })
})
