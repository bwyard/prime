import { describe, expect, it } from 'vitest'
import {
  barAndBeat,
  euclideanHit,
  loopPosition,
  ratchet,
  ratchetPosition,
  rotateStep,
  swing,
  unswing,
} from '../index'

const count = (length: number, from = 0): readonly number[] => Array.from({ length }, (_, n) => from + n)

/** The same numbers on every run, spread evenly over the range. */
const spread = (low: number, high: number, step: number): readonly number[] =>
  count(2_000).map(n => low + (((n + 1) * step) % 1) * (high - low))

const POSITIONS = spread(-1_000_000, 1_000_000, Math.SQRT2)
const SHARES = spread(0.05, 0.95, Math.sqrt(3))
const LENGTHS = spread(0.25, 64, Math.sqrt(7))
const REPEATS = spread(1, 64, Math.sqrt(5)).map(Math.floor)
const NOT_FINITE = [NaN, Infinity, -Infinity]

/** The positions at which a rule does not hold. */
const broken = (rule: (position: number, n: number) => boolean): readonly number[] =>
  POSITIONS.filter((position, n) => !rule(position, n))

const pattern = (hits: number, steps: number, rotation = 0): string =>
  count(steps).map(step => euclideanHit(step, hits, steps, rotation) ? 'x' : '.').join('')

it('the examples in the documentation are right', () => {
  expect(count(8).filter(step => euclideanHit(step, 3, 8, 0))).toEqual([0, 3, 6])
  expect([pattern(5, 8), pattern(5, 8, -2)]).toEqual(['x.x.xx.x', 'x.xx.xx.'])
  expect(count(4).map(step => rotateStep(step, 4, 1))).toEqual([3, 0, 1, 2])
  expect([ratchet(2.625, 4), ratchet(-0.25, 2)]).toEqual([[2, 0.5], [1, 0.5]])
  expect(count(4).map(repeat => ratchetPosition(5, repeat, 4))).toEqual([5, 5.25, 5.5, 5.75])
  expect(count(4).map(step => swing(step, 0.75))).toEqual([0, 1.5, 2, 3.5])
  expect([0, 0.75, 1.5, 1.75].map(moment => unswing(moment, 0.75))).toEqual([0, 0.5, 1, 1.5])
  expect([4, 11.5, 12, 21].map(beat => loopPosition(beat, 4, 8))).toEqual([4, 11.5, 4, 5])
  expect(loopPosition(unswing(19.25, 0.625), 0, 16)).toBe(3)
  expect([swing(3, 0.625), ...ratchet(3.625, 2)]).toEqual([3.25, 1, 0.25])
})

describe('hits spread over steps', () => {
  // From the list in Toussaint's paper of 2005.
  it.each([
    [2, 5, 'x.x..'],
    [3, 4, 'x.xx'],
    [3, 8, 'x..x..x.'],
    [4, 11, 'x..x..x..x.'],
    [5, 8, 'x.xx.xx.'],
    [5, 12, 'x..x.x..x.x.'],
    [7, 12, 'x.xx.x.xx.x.'],
    [7, 16, 'x..x.x.x..x.x.x.'],
    [9, 16, 'x.xx.x.x.xx.x.x.'],
    [11, 24, 'x..x.x.x.x.x..x.x.x.x.x.'],
    [13, 24, 'x.xx.x.x.x.x.xx.x.x.x.x.'],
  ])('E(%i, %i) is the published one, up to rotation', (hits, steps, published) => {
    expect(count(steps).map(rotation => pattern(hits, steps, rotation))).toContain(published)
  })

  it('every loop has exactly its hits, and whole loops change nothing', () => {
    const wrong = count(40, 1).flatMap(steps => count(steps + 1).filter(hits => {
      const found = pattern(hits, steps)
      return found.split('x').length - 1 !== hits
        || pattern(hits, steps, -3 * steps) !== found
        || count(steps, -2 * steps).some(step => euclideanHit(step, hits, steps, 0) !== (found[step + 2 * steps] === 'x'))
    }))
    expect(wrong).toEqual([])
  })

  it('too many hits fill the loop, and too few leave it empty', () => {
    expect([8, 9, 1e300, Infinity].map(hits => pattern(hits, 8))).toEqual(Array(4).fill('xxxxxxxx'))
    expect([0, 0.99, -3, -Infinity, NaN].map(hits => pattern(hits, 8))).toEqual(Array(5).fill('........'))
  })

  it('a loop without steps, or a step without a place, has no hits', () => {
    expect([0, 0.99, -8, NaN, Infinity].flatMap(steps => [3, 1e300].filter(hits => euclideanHit(0, hits, steps, 0)))).toEqual([])
    expect(NOT_FINITE.flatMap(number => [euclideanHit(number, 8, 8, 0), euclideanHit(0, 8, 8, number)])).not.toContain(true)
    expect([0, 0.99, -8, NaN, Infinity].map(steps => rotateStep(1, steps, 0))).toEqual(Array(5).fill(NaN))
    expect(NOT_FINITE.flatMap(number => [rotateStep(number, 8, 0), rotateStep(0, 8, number)])).toEqual(Array(6).fill(NaN))
  })

  it('a huge step keeps its place, and one that is rounded onto the end is the first', () => {
    expect([rotateStep(2 ** 80, 3, 0), rotateStep(0, 3, 2 ** 80)]).toEqual([1, 2])
    expect(rotateStep(-1, 1e300, 0)).toBe(0)
  })
})

describe('repeats inside a step', () => {
  it('the start of a repeat is in that repeat', () => {
    expect(broken((position, n) => {
      const [step, repeats] = [Math.floor(position), REPEATS[n]!]
      return count(repeats).every(repeat => {
        const [found, place] = ratchet(ratchetPosition(step, repeat, repeats), repeats)
        return found === repeat && place === 0
      })
    })).toEqual([])
  })

  it('a repeat and its place stay in range', () => {
    expect([...POSITIONS, -1e-20, 1e300].filter((position, n) => [REPEATS[n % 2_000]!, 1e300].some(repeats => {
      const [repeat, place] = ratchet(position, repeats)
      return !(repeat >= 0 && repeat < repeats && place >= 0 && place < 1)
    }))).toEqual([])
    expect(ratchet(-1e-20, 4)).toEqual([3, 1 - 2 ** -53])
  })

  it('without repeats there is no place', () => {
    expect([0, 0.99, -4, NaN, Infinity].flatMap(repeats => [...ratchet(0.5, repeats), ratchetPosition(0, 1, repeats)])).toEqual(Array(15).fill(NaN))
    expect(NOT_FINITE.flatMap(position => ratchet(position, 4))).toEqual(Array(6).fill(NaN))
  })
})

describe('swing', () => {
  it('moves the odd steps only, also below 0', () => {
    expect(count(6, -2).map(step => swing(step, 0.625))).toEqual([-2, -0.75, 0, 1.25, 2, 3.25])
  })

  it('keeps the order, and whole steps come back exactly', () => {
    expect(broken((position, n) => {
      const [share, step] = [SHARES[n]!, Math.floor(position)]
      return swing(position, share) <= swing(position + 1e-9, share)
        && unswing(position, share) <= unswing(position + 1e-9, share)
        && Math.abs(unswing(swing(position, share), share) - position) < 1e-8
        && unswing(swing(step, share), share) === step
    })).toEqual([])
  })

  it('half is straight', () => {
    expect(broken(position => swing(position, 0.5) === position && unswing(position, 0.5) === position)).toEqual([])
  })

  it('a step needs a length', () => {
    const shares = [0, 1, -0.5, 1.5, NaN, Infinity]
    expect(shares.flatMap(share => [0, 0.5, 1.5].flatMap(at => [swing(at, share), unswing(at, share)]))).toEqual(Array(36).fill(NaN))
    expect(NOT_FINITE.flatMap(at => [swing(at, 0.7), unswing(at, 0.7)])).toEqual(Array(6).fill(NaN))
  })
})

describe('loops', () => {
  it('a position stays in its loop, and one inside it stays the same', () => {
    expect(broken((position, n) => {
      const [start, length] = [SHARES[n]! * 100 - 50, LENGTHS[n]!]
      const looped = loopPosition(position, start, length)
      return looped >= start && looped < start + length && loopPosition(looped, start, length) === looped
    })).toEqual([])
  })

  it('a loop from 0 is a bar', () => {
    expect(broken(position => {
      const eighth = Math.floor(position) / 8
      return loopPosition(eighth, 0, 3.5) === barAndBeat(eighth, 3.5)[1]
    })).toEqual([])
  })

  it('a moment that is rounded onto the end is the start, at plain zero', () => {
    expect([-1e-20, -4, -0].map(position => loopPosition(position, 0, 4))).toEqual([0, 0, 0])
    expect(loopPosition(1 - 2 ** -53, 1, 1e10)).toBe(1)
  })

  it('a loop without length has no place', () => {
    expect([0, -4, NaN, Infinity].map(length => loopPosition(1, 0, length))).toEqual(Array(4).fill(NaN))
    expect(NOT_FINITE.flatMap(number => [loopPosition(number, 0, 4), loopPosition(1, number, 4)])).toEqual(Array(6).fill(NaN))
  })
})
