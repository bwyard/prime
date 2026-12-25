//! Pure planning: a task and its inputs become the exact list of commands to run.

use std::collections::BTreeSet;

use crate::cmd::{Cmd, Step};
use crate::project::{HARDWARE_TESTS, MUTATION_PACKAGES, SEMVER_PACKAGES};
use crate::task::Task;
use crate::tools::{Tools, Unpinned};

const PROPTEST_CI_SEED: &str = "20261118";
const MUTANTS_DIFF: &str = "target/mutants.diff";
const HOOKS_DIR: &str = ".githooks";
const PRE_COMMIT: &str = ".githooks/pre-commit";

/// Everything a plan may depend on, gathered once at the edge.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ctx {
    pub ci: bool,
    pub windows: bool,
    pub snapshots: bool,
    pub fuzz_targets: Vec<String>,
    /// What to build the fuzz targets for. The published `cargo-fuzz` otherwise picks musl, which is rarely installed.
    pub fuzz_host: String,
    pub base_ref: Option<String>,
    /// Crates that `base_ref` does not have, so there is nothing to compare them with.
    pub new_crates: Vec<String>,
    /// The share of the mutations to test, as `0/10` for the first of ten.
    pub shard: Option<String>,
    pub source_date_epoch: Option<String>,
}

/// The full plan: pinned tool installs when on CI (or asked for), then each leaf task's steps.
pub fn plan(task: &Task, ctx: &Ctx, tools: &Tools) -> Result<Vec<Step>, Unpinned> {
    let leaves = task.leaves();
    let needed: BTreeSet<&str> = match task {
        Task::Tools => tools.names(),
        _ => leaves.iter().flat_map(needs).copied().collect(),
    };
    let installs = if ctx.ci || *task == Task::Tools {
        tools.install(&needed)?
    } else {
        Vec::new()
    };
    Ok(installs
        .into_iter()
        .chain(leaves.iter().flat_map(|leaf| steps(leaf, ctx)))
        .collect())
}

fn needs(task: &Task) -> &'static [&'static str] {
    match task {
        Task::Test | Task::TestRepeat(_) => &["cargo-nextest"],
        Task::Deny => &["cargo-deny"],
        Task::Machete => &["cargo-machete"],
        Task::Semver if !SEMVER_PACKAGES.is_empty() => &["cargo-semver-checks"],
        Task::Wasm => &["wasm-pack"],
        Task::Coverage => &["cargo-llvm-cov", "cargo-nextest"],
        Task::Mutants => &["cargo-mutants", "cargo-nextest"],
        Task::Fuzz { .. } | Task::FuzzSmoke { .. } => &["cargo-fuzz"],
        Task::Snapshots => &["cargo-insta", "cargo-nextest"],
        Task::Deps => &["cargo-deny", "cargo-outdated"],
        _ => &[],
    }
}

fn nextest(ctx: &Ctx) -> Cmd {
    let profile = if ctx.ci { "ci" } else { "default" };
    Cmd::cargo(&[
        "nextest",
        "run",
        "--workspace",
        "--locked",
        "--no-tests=fail",
        "--profile",
        profile,
    ])
    .arg_if(ctx.snapshots, "--all-features")
    .env_if(ctx.ci, "PROPTEST_RNG_SEED", PROPTEST_CI_SEED)
}

fn fuzz(ctx: &Ctx, targets: &[String], seconds: u32) -> Vec<Step> {
    if ctx.windows {
        return vec![Step::skip(
            "fuzz",
            "libFuzzer needs a unix host; CI runs it on Linux",
        )];
    }
    if targets.is_empty() {
        return vec![Step::skip("fuzz", "no targets in fuzz/fuzz_targets")];
    }
    let nightly = Cmd::new(
        "rustup",
        &["toolchain", "install", "nightly", "--profile", "minimal"],
    )
    .step();
    let runs = targets.iter().map(|target| {
        Cmd::cargo(&[
            "+nightly",
            "fuzz",
            "run",
            "--target",
            &ctx.fuzz_host,
            target,
            "--",
        ])
        .args([format!("-max_total_time={seconds}")])
        .step()
    });
    [nightly].into_iter().chain(runs).collect()
}

fn packages(flag: &str, names: &[&str]) -> Vec<String> {
    names
        .iter()
        .flat_map(|name| [flag.to_owned(), (*name).to_owned()])
        .collect()
}

fn mutants(ctx: &Ctx) -> Vec<Step> {
    // Relative, so every mutated copy builds in its own folder. In a shared one they use each other's builds.
    let run = Cmd::cargo(&["mutants", "--test-tool", "nextest", "--cargo-arg=--locked"])
        .env("CARGO_TARGET_DIR", "target")
        .args(packages("--package", MUTATION_PACKAGES))
        .args(
            ctx.shard
                .iter()
                .flat_map(|shard| ["--shard".to_owned(), shard.clone()]),
        )
        .report_only();
    match &ctx.base_ref {
        Some(base) => vec![
            Cmd::new("git", &["diff"])
                .args([format!("{base}...HEAD")])
                .stdout_to(MUTANTS_DIFF)
                .step(),
            run.args(["--in-diff".to_owned(), MUTANTS_DIFF.to_owned()])
                .step(),
        ],
        None => vec![run.step()],
    }
}

fn semver(ctx: &Ctx) -> Vec<Step> {
    match (SEMVER_PACKAGES.is_empty(), &ctx.base_ref) {
        (true, _) => vec![Step::skip(
            "semver",
            "no library crates are published from this workspace",
        )],
        (false, None) => vec![Step::skip(
            "semver",
            "no baseline; set XTASK_BASE_REF to a git ref",
        )],
        (false, Some(base)) => {
            let (new, known): (Vec<&str>, Vec<&str>) = SEMVER_PACKAGES
                .iter()
                .partition(|name| ctx.new_crates.iter().any(|new| new == *name));
            let check = Cmd::cargo(&["semver-checks", "--baseline-rev", base])
                .args(packages("--package", &known))
                .step();
            new.into_iter()
                .map(|name| Step::skip(name, "new, so nothing to compare it with"))
                .chain((!known.is_empty()).then_some(check))
                .collect()
        }
    }
}

fn wasm() -> Vec<Step> {
    vec![
        Cmd::new("rustup", &["target", "add", "wasm32-unknown-unknown"]).step(),
        Cmd::new(
            "wasm-pack",
            &[
                "build",
                "crates/prime-wasm",
                "--target",
                "web",
                "--out-dir",
                "pkg",
                "--",
                "--locked",
            ],
        )
        .step(),
    ]
}

fn build(ctx: &Ctx) -> Cmd {
    let build = Cmd::cargo(&["build", "--workspace", "--release", "--locked"]);
    match &ctx.source_date_epoch {
        Some(epoch) => build.env("SOURCE_DATE_EPOCH", epoch),
        None => build,
    }
}

fn hooks(ctx: &Ctx) -> Vec<Step> {
    let use_dir = Cmd::new("git", &["config", "core.hooksPath", HOOKS_DIR]).step();
    if ctx.windows {
        return vec![use_dir];
    }
    vec![use_dir, Cmd::new("chmod", &["+x", PRE_COMMIT]).step()]
}

fn protect() -> Vec<Step> {
    vec![
        Cmd::new(
            "gh",
            &[
                "api",
                "--method",
                "PUT",
                "repos/bwyard/prime/branches/dev/protection",
                "--input",
                ".github/protection/dev.json",
            ],
        )
        .step(),
        Cmd::new(
            "gh",
            &[
                "api",
                "--method",
                "PUT",
                "repos/bwyard/prime/private-vulnerability-reporting",
            ],
        )
        .step(),
    ]
}

fn hw_test(tests: &[(&str, &str)]) -> Vec<Step> {
    if tests.is_empty() {
        return vec![Step::skip(
            "hw-test",
            "no hardware tests; list them in xtask/src/project.rs",
        )];
    }
    tests
        .iter()
        .map(|(package, test)| {
            Cmd::cargo(&[
                "test",
                "--locked",
                "--all-features",
                "--package",
                package,
                "--test",
                test,
                "--",
                "--ignored",
                "--test-threads=1",
            ])
            .step()
        })
        .collect()
}

fn steps(task: &Task, ctx: &Ctx) -> Vec<Step> {
    match task {
        Task::Fmt => vec![Cmd::cargo(&["fmt", "--all", "--check"]).step()],
        Task::Clippy => vec![
            Cmd::cargo(&[
                "clippy",
                "--workspace",
                "--all-targets",
                "--all-features",
                "--locked",
                "--",
                "-D",
                "warnings",
            ])
            .step(),
        ],
        Task::Test => vec![
            nextest(ctx).step(),
            Cmd::cargo(&["test", "--doc", "--workspace", "--locked"]).step(),
        ],
        Task::Deny => {
            vec![Cmd::cargo(&["deny", "--locked", "check", "--hide-inclusion-graph"]).step()]
        }
        Task::Machete => vec![Cmd::cargo(&["machete"]).step()],
        Task::Semver => semver(ctx),
        Task::Wasm => wasm(),
        Task::Coverage => vec![
            Cmd::new("rustup", &["component", "add", "llvm-tools-preview"]).step(),
            Cmd::cargo(&[
                "llvm-cov",
                "nextest",
                "--workspace",
                "--locked",
                "--lcov",
                "--output-path",
                "lcov.info",
            ])
            .env("NEXTEST_PROFILE", "coverage")
            .env_if(ctx.ci, "PROPTEST_RNG_SEED", PROPTEST_CI_SEED)
            .step(),
            Cmd::cargo(&["llvm-cov", "report", "--summary-only"]).step(),
        ],
        Task::Mutants => mutants(ctx),
        Task::Fuzz { target, seconds } => fuzz(ctx, std::slice::from_ref(target), *seconds),
        Task::FuzzSmoke { seconds } => fuzz(ctx, &ctx.fuzz_targets, *seconds),
        Task::Build => vec![build(ctx).step()],
        Task::Bench => vec![Cmd::cargo(&["bench", "--workspace", "--locked"]).step()],
        Task::Snapshots => vec![
            Cmd::cargo(&[
                "insta",
                "test",
                "--workspace",
                "--all-features",
                "--accept",
                "--test-runner",
                "nextest",
            ])
            .env("UPDATE_SNAPSHOTS", "1")
            .step(),
            Cmd::new(
                "git",
                &["status", "--short", "--", "*.png", "*.rs", "*.snap"],
            )
            .report_only()
            .step(),
        ],
        Task::TestRepeat(times) => (0..*times)
            .map(|_| {
                nextest(&Ctx {
                    ci: false,
                    ..ctx.clone()
                })
                .step()
            })
            .collect(),
        Task::Deps => vec![
            Cmd::cargo(&[
                "deny",
                "--locked",
                "check",
                "--hide-inclusion-graph",
                "advisories",
            ])
            .step(),
            Cmd::cargo(&["outdated", "--workspace", "--root-deps-only"])
                .report_only()
                .step(),
        ],
        Task::Hooks => hooks(ctx),
        Task::Protect => protect(),
        Task::HwTest => hw_test(HARDWARE_TESTS),
        Task::Check | Task::Ci | Task::ReleaseCheck | Task::Tools => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cmd::Gate;

    const MANIFEST: &str = include_str!("../tools.toml");

    fn tools() -> Tools {
        Tools::parse(MANIFEST).unwrap()
    }

    fn lines(task: &Task, ctx: &Ctx) -> Vec<String> {
        plan(task, ctx, &tools())
            .unwrap()
            .into_iter()
            .map(|step| match step {
                Step::Run(cmd) => cmd.to_string(),
                Step::Skip { what, why } => format!("skip {what}: {why}"),
            })
            .collect()
    }

    fn local() -> Ctx {
        Ctx {
            fuzz_targets: vec!["parse".into()],
            fuzz_host: "x86_64-unknown-linux-gnu".into(),
            ..Ctx::default()
        }
    }

    #[test]
    fn given_every_task_when_planned_then_each_needed_tool_is_pinned() {
        let all = [
            Task::Ci,
            Task::ReleaseCheck,
            Task::Mutants,
            Task::Snapshots,
            Task::Deps,
            Task::Wasm,
            Task::Bench,
            Task::TestRepeat(2),
            Task::Fuzz {
                target: "parse".into(),
                seconds: 1,
            },
        ];
        let ci = Ctx {
            ci: true,
            ..local()
        };
        let unplanned: Vec<&Task> = all
            .iter()
            .filter(|task| plan(task, &ci, &tools()).is_err())
            .collect();
        assert!(unplanned.is_empty(), "{unplanned:?}");
    }

    #[test]
    fn given_check_locally_when_planned_then_it_runs_every_gate_without_installing_tools() {
        let plan = lines(&Task::Check, &local());
        assert!(plan.iter().all(|line| !line.contains("binstall")));
        let missing: Vec<&str> = [
            "cargo fmt --all --check",
            "cargo clippy",
            "cargo nextest run",
            "cargo deny --locked check",
            "cargo machete",
        ]
        .into_iter()
        .filter(|expected| !plan.iter().any(|line| line.contains(expected)))
        .collect();
        assert!(missing.is_empty(), "{missing:?}");
    }

    #[test]
    fn given_ci_when_planned_then_tools_are_installed_once_and_tests_use_the_ci_profile_and_fixed_seed()
     {
        let plan = lines(
            &Task::Ci,
            &Ctx {
                ci: true,
                ..local()
            },
        );
        let nextest_installs = plan
            .iter()
            .filter(|line| line.contains("binstall") && line.contains("cargo-nextest@="))
            .count();
        assert_eq!(nextest_installs, 1);
        assert!(plan.iter().any(|line| {
            line.contains(&format!("PROPTEST_RNG_SEED={PROPTEST_CI_SEED}"))
                && line.contains("--profile ci")
        }));
    }

    #[test]
    fn given_a_cargo_build_or_test_when_planned_then_it_is_locked() {
        let unlocked: Vec<String> = lines(&Task::ReleaseCheck, &local())
            .into_iter()
            .filter(|line| {
                [" build ", " nextest ", " clippy ", "--doc"]
                    .iter()
                    .any(|word| line.contains(word))
            })
            .filter(|line| !line.contains("--locked"))
            .collect();
        assert!(unlocked.is_empty(), "{unlocked:?}");
    }

    #[test]
    fn given_coverage_when_planned_then_slow_tests_get_more_time() {
        let plan = lines(&Task::Coverage, &local());
        assert!(
            plan.iter()
                .any(|line| line.contains("NEXTEST_PROFILE=coverage")
                    && line.contains("llvm-cov nextest"))
        );
    }

    #[test]
    fn given_windows_when_fuzzing_then_the_step_is_skipped_with_a_reason() {
        let plan = lines(
            &Task::FuzzSmoke { seconds: 5 },
            &Ctx {
                windows: true,
                ..local()
            },
        );
        assert!(matches!(plan.as_slice(), [only] if only.starts_with("skip fuzz:")));
    }

    #[test]
    fn given_linux_when_fuzz_smoke_runs_then_nightly_is_installed_once_and_each_target_runs_for_the_given_seconds()
     {
        let ctx = Ctx {
            fuzz_targets: vec!["parse".into(), "render".into()],
            ..local()
        };
        assert_eq!(
            lines(&Task::FuzzSmoke { seconds: 7 }, &ctx),
            vec![
                "rustup toolchain install nightly --profile minimal",
                "cargo +nightly fuzz run --target x86_64-unknown-linux-gnu parse -- -max_total_time=7",
                "cargo +nightly fuzz run --target x86_64-unknown-linux-gnu render -- -max_total_time=7",
            ]
        );
    }

    #[test]
    fn given_a_shard_when_mutants_run_then_only_that_share_is_tested() {
        let shared = |shard: Option<&str>, base_ref: Option<&str>| {
            let ctx = Ctx {
                shard: shard.map(str::to_owned),
                base_ref: base_ref.map(str::to_owned),
                ..Ctx::default()
            };
            mutants(&ctx)
                .iter()
                .any(|step| format!("{step:?}").contains("\"--shard\", \"3/10\""))
        };
        assert!(shared(Some("3/10"), None));
        assert!(shared(Some("3/10"), Some("origin/main")));
        assert!(!shared(None, Some("origin/main")));
    }

    #[test]
    fn given_a_base_ref_when_mutants_run_then_only_the_diff_is_mutated_and_failures_are_reported_not_fatal()
     {
        let ctx = Ctx {
            base_ref: Some("origin/main".into()),
            ..local()
        };
        let steps = plan(&Task::Mutants, &ctx, &tools()).unwrap();
        let commands: Vec<&Cmd> = steps
            .iter()
            .filter_map(|step| match step {
                Step::Run(cmd) => Some(cmd),
                Step::Skip { .. } => None,
            })
            .collect();
        assert!(matches!(commands.as_slice(), [diff, mutate]
            if diff.stdout.is_some() && mutate.args.contains(&"--in-diff".to_owned()) && mutate.gate == Gate::Report));
    }

    #[test]
    fn given_test_repeat_when_planned_then_the_suite_runs_that_many_times_without_retries() {
        let plan = lines(
            &Task::TestRepeat(5),
            &Ctx {
                ci: true,
                ..local()
            },
        );
        let runs: Vec<&String> = plan
            .iter()
            .filter(|line| line.contains("nextest run"))
            .collect();
        assert_eq!(runs.len(), 5);
        assert!(runs.iter().all(|line| line.contains("--profile default")));
    }

    #[test]
    fn given_a_source_date_epoch_when_building_then_it_is_passed_to_the_build() {
        let plan = lines(
            &Task::Build,
            &Ctx {
                source_date_epoch: Some("1700000000".into()),
                ..local()
            },
        );
        assert_eq!(
            plan,
            vec!["SOURCE_DATE_EPOCH=1700000000 cargo build --workspace --release --locked"]
        );
    }

    #[test]
    fn given_snapshots_on_the_canonical_os_when_testing_then_all_features_are_enabled() {
        let plan = lines(
            &Task::Test,
            &Ctx {
                snapshots: true,
                ..local()
            },
        );
        assert!(
            plan.first()
                .is_some_and(|line| line.contains("--all-features"))
        );
    }

    #[test]
    fn given_hooks_when_planned_then_git_uses_the_committed_hooks_and_unix_makes_them_executable() {
        let windows = lines(
            &Task::Hooks,
            &Ctx {
                windows: true,
                ..local()
            },
        );
        let unix = lines(&Task::Hooks, &local());
        assert_eq!(
            (windows, unix),
            (
                vec!["git config core.hooksPath .githooks".to_owned()],
                vec![
                    "git config core.hooksPath .githooks".to_owned(),
                    "chmod +x .githooks/pre-commit".to_owned()
                ],
            )
        );
    }

    #[test]
    fn given_the_rules_of_dev_when_read_then_every_required_check_is_a_job_that_runs() {
        let rules = include_str!("../../.github/protection/dev.json");
        let jobs = include_str!("../../.github/workflows/ci.yml")
            .lines()
            .filter_map(|line| line.strip_prefix("    name: "))
            .collect::<BTreeSet<_>>();
        let required = rules
            .lines()
            .filter_map(|line| line.trim().strip_prefix("{ \"context\": \""))
            .filter_map(|rest| rest.split('"').next())
            .collect::<BTreeSet<_>>();
        assert!(!required.is_empty());
        assert!(required.is_subset(&jobs), "{required:?} {jobs:?}");
    }

    #[test]
    fn given_the_crates_when_semver_is_planned_then_none_is_left_out() {
        let crates = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../crates"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect::<BTreeSet<_>>();
        let checked = SEMVER_PACKAGES
            .iter()
            .map(|&name| name.to_owned())
            .collect();
        assert_eq!(crates, checked);
    }

    #[test]
    fn given_the_crates_when_mutations_are_planned_then_only_the_bindings_are_left_out() {
        let left_out = SEMVER_PACKAGES
            .iter()
            .filter(|name| !MUTATION_PACKAGES.contains(name))
            .collect::<Vec<_>>();
        assert_eq!(left_out, [&"prime-wasm"]);
    }

    #[test]
    fn given_a_crate_the_base_lacks_when_semver_is_planned_then_only_that_one_is_skipped() {
        let with = |new_crates: Vec<String>| Ctx {
            base_ref: Some("origin/dev".into()),
            new_crates,
            ..local()
        };
        let flag = format!("--package {}", SEMVER_PACKAGES[0]);
        let all = lines(&Task::Semver, &with(Vec::new()));
        let without_first = lines(&Task::Semver, &with(vec![SEMVER_PACKAGES[0].to_owned()]));
        assert_eq!(all.len(), 1);
        assert!(all[0].contains(&flag));
        assert_eq!(without_first.len(), 2);
        assert!(without_first[0].contains(SEMVER_PACKAGES[0]));
        assert_eq!(
            without_first[1],
            all[0].replacen(&format!(" {flag}"), "", 1)
        );
    }

    fn hw_lines(tests: &[(&str, &str)]) -> Vec<String> {
        hw_test(tests)
            .into_iter()
            .map(|step| match step {
                Step::Run(cmd) => cmd.to_string(),
                Step::Skip { what, why } => format!("skip {what}: {why}"),
            })
            .collect()
    }

    #[test]
    fn given_hardware_tests_when_planned_then_each_runs_its_ignored_tests_serially() {
        assert_eq!(
            [hw_lines(&[("demo-bus", "hardware")]), hw_lines(&[])],
            [
                vec!["cargo test --locked --all-features --package demo-bus --test hardware -- --ignored --test-threads=1".to_owned()],
                vec!["skip hw-test: no hardware tests; list them in xtask/src/project.rs".to_owned()],
            ]
        );
    }
}
