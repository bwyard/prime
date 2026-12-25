//! The one runner: print each step, execute it from the workspace root, stop at the first gating failure.

use std::env;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, bail};

use crate::cmd::{Cmd, Gate, Step};

const SET_BY_CARGO_RUN: [&str; 5] = [
    "CARGO_PKG_",
    "CARGO_MANIFEST_",
    "CARGO_BIN_",
    "CARGO_CRATE_",
    "CARGO_PRIMARY_PACKAGE",
];

fn set_by_cargo_run() -> Vec<OsString> {
    env::vars_os()
        .map(|(key, _)| key)
        .filter(|key| {
            key.to_str().is_some_and(|key| {
                SET_BY_CARGO_RUN
                    .iter()
                    .any(|prefix| key.starts_with(prefix))
            })
        })
        .collect()
}

fn say(line: &str) {
    let _ = writeln!(io::stderr().lock(), "{line}");
}

fn stdout_for(root: &Path, cmd: &Cmd) -> anyhow::Result<Stdio> {
    match &cmd.stdout {
        Some(relative) => {
            let path = root.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            Ok(File::create(&path)
                .with_context(|| format!("creating {}", path.display()))?
                .into())
        }
        None => Ok(Stdio::inherit()),
    }
}

fn execute_one(root: &Path, cmd: &Cmd) -> anyhow::Result<()> {
    say(&format!("$ {cmd}"));
    let status = set_by_cargo_run()
        .iter()
        .fold(Command::new(&cmd.program), |mut command, key| {
            command.env_remove(key);
            command
        })
        .args(&cmd.args)
        .envs(cmd.env.iter().map(|(key, value)| (key, value)))
        .current_dir(root)
        .stdout(stdout_for(root, cmd)?)
        .status()
        .with_context(|| format!("could not start `{}`", cmd.program))?;
    match (status.success(), cmd.gate) {
        (true, _) => Ok(()),
        (false, Gate::Report) => {
            say(&format!(
                "  reported, not gating: `{cmd}` exited with {status}"
            ));
            Ok(())
        }
        (false, Gate::Fail) => bail!("`{cmd}` failed with {status}"),
    }
}

/// Run every step in order, failing fast.
pub fn execute(root: &Path, plan: &[Step]) -> anyhow::Result<()> {
    plan.iter().try_for_each(|step| match step {
        Step::Run(cmd) => execute_one(root, cmd),
        Step::Skip { what, why } => {
            say(&format!("- skip {what}: {why}"));
            Ok(())
        }
    })
}
