import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import {
  curl2d, curl3d, domainWarp2d, domainWarp3d, fbm2d, fbm3d, perlin2d, perlin3d, simplex2d, simplex3d,
  valueNoise2d, valueNoise3d, worley2d,
} from '../index'

const FUNCTIONS: Functions = {
  'value_noise_2d': valueNoise2d,
  'perlin_2d': perlin2d,
  'simplex_2d': simplex2d,
  'worley_2d, seed 7': (x, y) => worley2d(x, y, 7),
  'fbm_2d, 3, 2.1, 0.4': (x, y) => fbm2d(x, y, 3, 2.1, 0.4),
  'domain_warp_2d, 2, 2.1, 0.4, 1.5': (x, y) => domainWarp2d(x, y, 2, 2.1, 0.4, 1.5),
  'curl_2d, 0.1': (x, y) => curl2d(x, y, 0.1),
  'value_noise_3d': valueNoise3d,
  'perlin_3d': perlin3d,
  'simplex_3d': simplex3d,
  'fbm_3d, 3, 2.1, 0.4': (x, y, z) => fbm3d(x, y, z, 3, 2.1, 0.4),
  'domain_warp_3d, 2, 2.1, 0.4, 1.5': (x, y, z) => domainWarp3d(x, y, z, 2, 2.1, 0.4, 1.5),
  'curl_3d, 0.1': (x, y, z) => curl3d(x, y, z, 0.1),
}

const values = stored('prime-noise')

describe('the values of the Rust crate', () => {
  it('has every function of the file', () => {
    expect(Object.keys(FUNCTIONS).sort()).toEqual(values.names)
  })

  it.each(values.names)('%s', (name) => {
    expect(values.differences(FUNCTIONS, name)).toEqual([])
  })
})
