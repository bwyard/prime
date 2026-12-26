import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import * as spatial from '../index'

type Place = [number, number, number]

const LOW: Place = [-1.5, -2, -1]
const HIGH: Place = [2, 1, 3]
/** A leaning room, whose walls all face inwards. */
const ROOM: readonly [number, number, number, number][] = [
  [0.8, 0.6, 0, 3], [-0.6, 0.8, 0, 2.5], [0, -1, 0, 2], [0, 0.6, -0.8, 3.5], [-1, 0, 0, 4], [0.48, 0, 0.8772685, 2.25],
]

const ray = (hit: (from: Place, way: Place) => number | null) =>
  (x: number, y: number, z: number, a: number, b: number, c: number) => hit([x, y, z], [a - x, b - y, c - z]) ?? []
const far = (x: number, y: number, z: number): Place => [x + 1.5, y + 0.5, z + 2]

const FUNCTIONS: Functions = {
  ray_aabb: ray((from, way) => spatial.rayAabb(from, way, LOW, HIGH)),
  ray_sphere: ray((from, way) => spatial.raySphere(from, way, [0.5, -0.5, 1], 2)),
  ray_plane: ray((from, way) => spatial.rayPlane(from, way, [0.48, 0.6, 0.64], 1.3)),
  aabb_overlaps: (x, y, z) => Number(spatial.aabbOverlaps(LOW, HIGH, [x, y, z], far(x, y, z))),
  aabb_contains: (x, y, z) => Number(spatial.aabbContains(LOW, HIGH, [x, y, z])),
  aabb_union: (x, y, z) => spatial.aabbUnion(LOW, HIGH, [x, y, z], far(x, y, z)).flat(),
  aabb_closest_point: (x, y, z) => spatial.aabbClosestPoint(LOW, HIGH, [x, y, z]),
  frustum_cull_sphere: (x, y, z) => Number(spatial.frustumCullSphere(ROOM, [x, y, z], 0.5)),
  frustum_cull_aabb: (x, y, z) => Number(spatial.frustumCullAabb([x, y, z], far(x, y, z), ROOM)),
}

const values = stored('prime-spatial')

describe('the values of the Rust crate', () => {
  it('has every function of the file', () => {
    expect(Object.keys(FUNCTIONS).sort()).toEqual(values.names)
  })

  it.each(values.names)('%s', (name) => {
    expect(values.differences(FUNCTIONS, name)).toEqual([])
  })
})
