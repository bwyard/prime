import { describe, expect, it } from 'vitest'
import { stored, type Functions } from '../../../../tests/values/values'
import * as random from '../index'

const wave = (x: number): number => Math.sin(1.3 * x) + 0.4 * x

/** Two draws in a row: the second shows whether the seed after the first is right. */
const twice = (draw: (seed: bigint) => [number, bigint]) => (seed: number): readonly number[] => {
  const [one, next] = draw(BigInt(seed))
  return [one, draw(next)[0]]
}

const FUNCTIONS: Functions = {
  prng_next: (s) => random.prngNext(s)[0],
  'prng_range_f32, -3, 5': (s) => random.prngRange(s, -3, 5)[0],
  'prng_range_usize, 100': (s) => random.prngRangeInt(s, 100)[0],
  'prng_bool, 0.3': (s) => Number(random.prngBool(s, 0.3)[0]),
  'prng_next_with_entropy, 12345': (s) => {
    const [value, next] = random.prngNextWithEntropy(s, 12345)
    return [value, random.prngNext(next)[0]]
  },
  prng_next_64: twice(random.prngNext64),
  'prng_range_f64, -3, 5': twice((s) => random.prngRange64(s, -3, 5)),
  prng_gaussian_64: twice(random.prngGaussian64),
  prng_gaussian: (s) => random.prngGaussian(s)[0],
  'prng_exponential, 1.7': (s) => random.prngExponential(s, 1.7)[0],
  'weighted_choice, 0.5, 2, 1, 3': (s) => random.weightedChoice(s, [0.5, 2, 1, 3])[0],
  'prng_shuffled, 1 to 7': (s) => random.prngShuffled(s, [1, 2, 3, 4, 5, 6, 7])[0],
  prng_gaussian_pair: (s) => random.prngGaussianPair(s).slice(0, 2),
  'prng_disk_uniform, 2.5': (s) => random.prngDiskUniform(s, 2.5).slice(0, 2),
  'prng_annulus_uniform, 1.5, 4': (s) => random.prngAnnulusUniform(s, 1.5, 4).slice(0, 2),
  halton_3d: random.halton3d,
  'monte_carlo_1d, -1, 2, 20': (s) => random.monteCarlo1d(s, wave, -1, 2, 20)[0],
  'monte_carlo_2d, -1, 2, 1, 5, 20': (s) => random.monteCarlo2d(s, (x, y) => wave(x) + y, -1, 2, 1, 5, 20)[0],
  'monte_carlo_1d_with_variance, -1, 2, 20': (s) => random.monteCarlo1dWithVariance(s, wave, -1, 2, 20).slice(0, 2),
  'poisson_disk_2d, 9, 7, 2.5, 12': (s) => random.poissonDisk2d(s, 9, 7, 2.5, 12)[0].flat(),
  'memoize_1d, 1, 3, 5, at a ten thousandth': (s) => random.memoize1d(wave, 1, 3, 5)(s / 10000),
}

const values = stored('prime-random')

describe('the values of the Rust crate', () => {
  it('has every function of the file', () => {
    expect(Object.keys(FUNCTIONS).sort()).toEqual(values.names)
  })

  it.each(values.names)('%s', (name) => {
    expect(values.differences(FUNCTIONS, name)).toEqual([])
  })
})
