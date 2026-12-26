import { readFileSync } from 'node:fs'

type Case = readonly [given: readonly number[], result: readonly number[]]
export type Functions = Readonly<Record<string, (...given: number[]) => number | readonly number[]>>
export type Difference = Readonly<{ given: readonly number[]; result: readonly number[]; found: readonly number[] }>

/** The names of the functions in the file of a Rust crate, and for a function its cases that come out differently here. */
export const stored = (crate: string): Readonly<{ names: readonly string[]; differences: (functions: Functions, name: string) => readonly Difference[] }> => {
  const file = new URL(`../../crates/${crate}/tests/values.json`, import.meta.url)
  const cases = JSON.parse(readFileSync(file, 'utf8')) as Readonly<Record<string, readonly Case[]>>
  return {
    names: Object.keys(cases).sort(),
    differences: (functions, name) =>
      (cases[name] ?? [])
        .map(([given, result]) => ({ given, result, found: [functions[name]?.(...given) ?? []].flat() }))
        // Rust counts with 32 bits, so the last digits differ.
        .filter(({ result, found }) =>
          found.length !== result.length || !result.every((value, n) => Math.abs(value - (found[n] ?? Infinity)) <= 1e-4 * Math.max(1, Math.abs(value)))),
  }
}
