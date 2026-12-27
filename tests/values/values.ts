import { readFileSync } from 'node:fs'

type Case = readonly [given: readonly number[], result: readonly number[]]
export type Functions = Readonly<Record<string, (...given: number[]) => number | readonly number[]>>
export type Difference = Readonly<{ given: readonly number[]; result: readonly number[]; found: readonly number[] }>

/** Rust counts with 32 bits in most crates, so the last digits differ. */
const close = (rust: number, here: number): boolean => Math.abs(rust - here) <= 1e-4 * Math.max(1, Math.abs(rust))

/** New functions that TypeScript does not have, as `crate::function`. */
const RUST_ONLY = readFileSync(new URL('rust-only.txt', import.meta.url), 'utf8').split(/\s+/)

/**
 * The names of the functions in the file of a Rust crate that TypeScript has too, and for a function its cases that come out differently here.
 * A crate that counts with 64 bits can pass `Object.is` as `same`: then every bit has to be the same.
 */
export const stored = (crate: string, same: (rust: number, here: number) => boolean = close): Readonly<{ names: readonly string[]; differences: (functions: Functions, name: string) => readonly Difference[] }> => {
  const file = new URL(`../../crates/${crate}/tests/values.json`, import.meta.url)
  const cases = JSON.parse(readFileSync(file, 'utf8')) as Readonly<Record<string, readonly Case[]>>
  return {
    names: Object.keys(cases).filter((name) => !RUST_ONLY.includes(`${crate}::${name.split(',')[0]}`)).sort(),
    differences: (functions, name) =>
      (cases[name] ?? [])
        .map(([given, result]) => ({ given, result, found: [functions[name]?.(...given) ?? []].flat() }))
        .filter(({ result, found }) =>
          found.length !== result.length || !result.every((value, n) => same(value, found[n] ?? Infinity))),
  }
}
