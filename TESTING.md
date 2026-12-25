# Testing

Every change starts with a test that fails. A bug fix keeps the test that showed the bug.

## What can go wrong, and what catches it

| Risk | Caught by |
|---|---|
| A formula that gives a wrong value | The tests in each crate, with values worked out by hand or from the literature |
| An example in the documentation that is wrong | Every Rust example, READMEs included, runs as a test |
| The same input gives another result the second time | The tests on seeds, and [ADR-001](docs/adr/001-pure-functions-only.md): no function keeps anything |
| Rust and TypeScript disagree | The TypeScript tests compare with values from Rust. Rust is right |
| An audio function that asks for memory while sound plays | `crates/prime-render/tests/samples.rs` counts allocations |
| A change that breaks code using the crates | `cargo xtask semver` compares the public functions |
| The browser package no longer builds | `cargo xtask wasm` |
| A dependency with a known hole or an unsuitable licence | `cargo xtask deny` |
| A test that passes whatever the code does | `cargo xtask mutants` |

## What no test covers yet

- **Rules that hold for every input.** Only `prime-tempo` is tested with random values; the other crates use chosen ones.
- **The browser package beyond building it.** Nothing calls it from JavaScript.
- **Speed.** The benchmarks are run by hand, and nothing compares them.

## Running

| Command | When |
|---|---|
| `cargo xtask check` | Before every commit. `cargo xtask hooks` makes git do it |
| `cargo xtask mutants` | After changing a formula. With `XTASK_BASE_REF=origin/dev`, only what changed |
| `cargo xtask coverage` | To find code no test reaches |
| `cargo bench -p prime-random` | After changing something that has to be fast |
| `pnpm lint && pnpm typecheck && pnpm test` | Before a push that touches TypeScript |

CI runs the same commands. Once a week it tests every mutation.
