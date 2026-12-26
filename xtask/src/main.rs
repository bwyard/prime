//! `cargo xtask <task>`: every recurring command as a tested plan, run the same way locally and in CI.

#![forbid(unsafe_code)]

mod cmd;
#[cfg(test)]
mod parity;
mod plan;
mod project;
mod run;
mod task;
mod tools;

use std::collections::BTreeSet;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use crate::plan::Ctx;
use crate::tools::Tools;

const TOOLS: &str = include_str!("../tools.toml");

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn flag(name: &str) -> bool {
    env::var(name).is_ok_and(|value| value == "true")
}

fn non_empty(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

fn fuzz_targets(root: &Path) -> Vec<String> {
    fs::read_dir(root.join("fuzz").join("fuzz_targets"))
        .map_or_else(
            |_| BTreeSet::new(),
            |entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.path())
                    .filter(|path| path.extension() == Some(OsStr::new("rs")))
                    .filter_map(|path| path.file_stem().and_then(OsStr::to_str).map(str::to_owned))
                    .collect()
            },
        )
        .into_iter()
        .collect()
}

fn last_commit_time(root: &Path) -> Option<String> {
    Command::new("git")
        .args(["log", "-1", "--format=%ct"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

/// The crates `base` does not have. None when git cannot tell, so that nothing goes unchecked by accident.
fn new_crates(root: &Path, base: Option<&str>) -> Vec<String> {
    base.and_then(|base| {
        Command::new("git")
            .args(["ls-tree", "--name-only", &format!("{base}:crates")])
            .current_dir(root)
            .output()
            .ok()
    })
    .filter(|output| output.status.success())
    .and_then(|output| String::from_utf8(output.stdout).ok())
    .map_or_else(Vec::new, |known| {
        project::SEMVER_PACKAGES
            .iter()
            .filter(|name| !known.lines().any(|line| line == **name))
            .map(|&name| name.to_owned())
            .collect()
    })
}

fn context(root: &Path) -> Ctx {
    let base_ref = non_empty("XTASK_BASE_REF");
    Ctx {
        ci: flag("CI"),
        windows: cfg!(windows),
        snapshots: flag("XTASK_SNAPSHOTS"),
        fuzz_targets: fuzz_targets(root),
        fuzz_host: format!(
            "{}-{}",
            env::consts::ARCH,
            if cfg!(target_os = "macos") {
                "apple-darwin"
            } else {
                "unknown-linux-gnu"
            }
        ),
        new_crates: new_crates(root, base_ref.as_deref()),
        base_ref,
        shard: non_empty("XTASK_SHARD"),
        source_date_epoch: non_empty("SOURCE_DATE_EPOCH").or_else(|| last_commit_time(root)),
    }
}

fn run() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let task = task::parse(&args)?;
    let root = workspace_root();
    let steps = plan::plan(&task, &context(&root), &Tools::parse(TOOLS)?)?;
    run::execute(&root, &steps)
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            let _ = writeln!(io::stderr().lock(), "error: {err:#}");
            ExitCode::FAILURE
        }
    }
}
