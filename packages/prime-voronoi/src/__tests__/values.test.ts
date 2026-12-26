import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import * as voronoi from '../index'

const SEEDS: readonly [number, number][] = [[-3, -2], [2.5, -3.5], [0.5, 0.25], [-2, 3], [3.5, 2], [0, -4.5]]

const FUNCTIONS: Functions = {
  voronoi_nearest_2d: (x, y) => voronoi.voronoiNearest2d([x, y], SEEDS) ?? [],
  voronoi_f1_f2_2d: (x, y) => voronoi.voronoiF1F2_2d([x, y], SEEDS) ?? [],
  lloyd_relax_step_2d: (a, b, c, d, e, f) => voronoi.lloydRelaxStep2d(SEEDS, [[a, b], [c, d], [e, f], [b, e], [f, c]]).flat(),
  delaunay_2d: (a, b, c, d, e, f) => voronoi.delaunay2d([...SEEDS, [a, b], [c, d], [e, f]]).flat(),
}

const values = stored('prime-voronoi')

describe('the values of the Rust crate', () => {
  it('has every function of the file', () => {
    expect(Object.keys(FUNCTIONS).sort()).toEqual(values.names)
  })

  it.each(values.names)('%s', (name) => {
    expect(values.differences(FUNCTIONS, name)).toEqual([])
  })
})
