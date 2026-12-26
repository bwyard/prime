import { describe, expect, it } from 'vitest'
import { render, samples, type Samples } from '../index'

const RATE = 48_000

/** Depends on both the state and the time, so an error in either shows up. */
const step = (state: number, t: number): [number, number] => [Math.sin(state) + Math.sin(t * 700), state * 0.999 + 0.1]

type Block<S> = Readonly<{ block: readonly number[]; rest: Samples<S> }>

const take = <S>(source: Samples<S>, count: number): Block<S> =>
  Array.from({ length: count }).reduce<Block<S>>(({ block, rest }) => {
    const [sample, next] = rest.take()
    return { block: [...block, sample], rest: next }
  }, { block: [], rest: source })

const inBlocks = (total: number, size: number): readonly number[] =>
  Array.from({ length: Math.ceil(total / size) }, (_, n) => n * size)
    .reduce<Readonly<{ state: number; found: readonly number[] }>>(({ state, found }, start) => {
      const { block, rest } = take(samples(state, RATE, start, step), Math.min(size, total - start))
      return { state: rest.state, found: [...found, ...block] }
    }, { state: 0.5, found: [] }).found

describe('samples', () => {
  it('the example in the documentation is right', () => {
    const count = (n: number): [number, number] => [n, n + 1]
    const [first, rest] = samples(0, RATE, 0, count).take()
    const [second] = rest.take()
    const [again] = samples(rest.state, RATE, 1, count).take()
    expect([first, second, again]).toEqual([0, 1, 1])
  })

  it.each([1, 7, 64, 480, 1_000, 4_096])('blocks of %i give the same samples as one render', (size) => {
    expect(inBlocks(1_000, size)).toEqual(render(0.5, RATE, 1_000, step))
  })

  it('has the starting state when nothing is taken', () => {
    expect(samples(0.5, RATE, 9, step).state).toBe(0.5)
  })

  it('time continues from the start sample', () => {
    expect(take(samples(null, 10, 25, (_, t) => [t, null]), 2).block).toEqual([2.5, 26 * 0.1])
  })

  it('taking a sample twice gives the same one', () => {
    const source = samples(0.5, RATE, 0, step)
    expect(source.take()[0]).toBe(source.take()[0])
    expect(source.state).toBe(0.5)
  })
})
