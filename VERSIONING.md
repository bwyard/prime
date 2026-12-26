# Versions

Prime follows [Semantic Versioning](https://semver.org). All crates and all TypeScript packages have the same number and are released together, so one number says which ones belong to each other.

## Which number goes up

| | When | Example |
|---|---|---|
| **Patch** 1.2.**1** | Only repairs. Nothing new, and no code has to change | A result that was wrong, a faster function, better documentation |
| **Minor** 1.**3**.0 | Something new. Code that works today keeps working | A new function or crate, a wider range of a dependency, a function that becomes deprecated |
| **Major** **2**.0.0 | A large set of new features, together with the breaking changes that were saved up for it | See below |

If a release has several kinds of change, the highest one counts.

## What breaks code

These wait for a major version:

- Removing or renaming a public function, type, field or crate
- Changing what a function takes or returns, also by adding a required argument
- Adding a field to a struct that others can build, or a case to an enum that others match on
- Asking for a newer version of a dependency whose types are in our functions, without still accepting the old one
- Changing the numbers a seed gives, or any other correct result, beyond rounding

These do not:

- New functions, types and crates
- Repairing a result that was wrong. The changelog says which results change
- Making TypeScript give the same as Rust, which is the reference
- Needing a newer Rust. Prime is built and tested with the newest stable one
- Anything that is not public, and the tools and tests in this repository

## When 2.0.0 comes

Not for one breaking change, and never because of a dependency. All of these have to be true:

1. It brings a large set of new features that is worth moving for.
2. Everything it removes was marked `#[deprecated]` in a minor version before, with what to use instead.
3. There is a guide for moving from 1.x, and someone followed it with a real project that uses Prime.
4. Bree decided it.

Until then a breaking change is done in another way: a new function next to the old one, or a range of versions for a dependency.

## Dependencies that others see

`prime-sdf` and `prime-signal` take and return vectors of [glam](https://docs.rs/glam). They accept glam 0.32, 0.33 and 0.34, so a program can stay on the one it has. CI tests the oldest and the newest.

A program that uses an older one than the newest can end up with two versions of glam, and then the compiler says that two types with the same name are different. This picks one for both:

```bash
cargo update -p glam --precise 0.32.1
```

A new glam is added to the range when the tests pass with it. The oldest leaves the range only in a major version.

## What the changelog says

[CHANGELOG.md](CHANGELOG.md) has a section for each version, written while the work is done and not afterwards. It says, for each crate:

- **Features:** what is new, with the names of the functions
- **Bug Fixes:** what was wrong, and which results change
- **Performance:** what is faster
- **Deprecated:** what will go, and what to use instead
- **TypeScript:** what is different there

## How a release is made

1. Everything for it is on `dev`, and CI passes.
2. The version is the same in `Cargo.toml` and in every `package.json`, and the changelog has its section.
3. `cargo xtask semver` finds nothing that breaks code. It does not see the types of dependencies, so those are checked by hand.
4. `main` is brought up to date with a pull request and a merge commit.
5. The tag `v1.2.0` is made on `main`, and all crates are published from there, in one go.
6. The projects that use Prime are told what is new.

Nothing is tagged or published from `dev`.
