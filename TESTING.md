# Testing

Every change starts with a test that fails. A bug fix keeps the test that showed the bug.

## What can go wrong, and what catches it

| Risk | Caught by |
|---|---|
| A formula that gives a wrong value | The tests in each crate, with values worked out by hand or from the literature |
| A formula that is right for the chosen numbers only | `tests/rules.rs` in each crate: rules that hold for every input, tried with thousands of random ones |
| A result that changes without anybody noticing | `tests/values.json` in each crate: results for many inputs, compared on every run |
| An example in the documentation that is wrong | Every Rust example, READMEs included, runs as a test |
| The same input gives another result the second time | The tests on seeds, and [ADR-001](docs/adr/001-pure-functions-only.md): no function keeps anything |
| Rust and TypeScript disagree | The TypeScript tests read the same `tests/values.json`. Rust is right |
| A function that only Rust has | `xtask/src/parity.rs` compares the names in Rust, TypeScript and the browser package, and lists the exceptions with a reason. New functions that are only in Rust are in `tests/values/rust-only.txt` |
| An audio function that asks for memory while sound plays | `crates/prime-render/tests/samples.rs` counts allocations |
| A change that breaks code using the crates | `cargo xtask semver` compares the public functions |
| The browser package no longer builds | `cargo xtask wasm` |
| A dependency with a known hole or an unsuitable licence | `cargo xtask deny` |
| A test that passes whatever the code does | `cargo xtask mutants` |

## What no test covers yet

- **Rendering has no stored results.** Its tests in Rust and TypeScript follow the same rules.
- **The browser package from JavaScript.** Tests in Rust call the newest bindings, and nothing calls any from JavaScript.
- **Speed.** The benchmarks are run by hand, and nothing compares them.

## Running

| Command | When |
|---|---|
| `cargo xtask check` | Before every commit. `cargo xtask hooks` makes git do it |
| `cargo xtask mutants` | After changing a formula. With `XTASK_BASE_REF=origin/dev`, only what changed |
| `cargo xtask coverage` | To find code no test reaches |
| `cargo bench -p prime-random` | After changing something that has to be fast |
| `pnpm lint && pnpm typecheck && pnpm test` | Before a push that touches TypeScript |

## Stored results

When a formula changes on purpose, write the files again and read what changed in them:

```sh
PRIME_UPDATE=1 cargo test --test values
```

A new function goes into `tests/values.rs` of its crate, and its name into `tests/values/rust-only.txt`, because TypeScript
and WASM are on hold. A function that TypeScript has too goes into `values.test.ts` of its package instead. Without one of
the two, the TypeScript test fails.

Most crates count with 32 bits and TypeScript with 64, so results may differ by 1e-4, or by 1e-4 of their size above 1.
`prime-tempo` counts with 64 bits in both, so there every bit is compared, and the sign of a zero too.

## Random numbers

Decimal numbers come from `numbers(0.1..5.0)` in `tests/numbers`, not from proptest's own ranges, which
[crash once in a while](https://github.com/proptest-rs/proptest/issues/683). A test finds the ones that slip in. When a
version of proptest with the fix is out, `tests/numbers` can go.

CI runs the same commands. Once a week it tests every mutation.
