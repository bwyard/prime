//! The task vocabulary and its command-line parser.

/// Everything `cargo xtask` can do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Task {
    Fmt,
    Clippy,
    Test,
    Deny,
    Machete,
    Semver,
    Wasm,
    Coverage,
    Mutants,
    Fuzz { target: String, seconds: u32 },
    FuzzSmoke { seconds: u32 },
    Build,
    Bench,
    Snapshots,
    TestRepeat(u32),
    Check,
    Ci,
    ReleaseCheck,
    Deps,
    Tools,
    Hooks,
    Protect,
    HwTest,
}

pub const USAGE: &str = "usage: cargo xtask <task>

  check                 fmt, clippy, test, deny, machete, semver
  ci                    check + coverage + fuzz-smoke + build (what CI gates on)
  release-check         check + reproducible release build
  fmt | clippy | test | deny | machete | semver | coverage | build | bench
  wasm                  build the browser package
  test-repeat <n>       run the suite n times to expose flakes
  snapshots             regenerate UI and text snapshots, list what changed
  fuzz <target> <secs>  fuzz one target
  fuzz-smoke [secs]     fuzz every target briefly (default 30s)
  mutants               mutation testing on the core crates (diff only when XTASK_BASE_REF is set, a share of it with XTASK_SHARD=0/10)
  deps                  advisories + outdated dependencies
  tools                 install the pinned tool versions from xtask/tools.toml
  hooks                 use the committed .githooks (pre-commit runs `cargo xtask check`)
  protect               the rules for `dev` and private reports of security problems, set on GitHub (needs an admin)
  hw-test               ignored tests that need real hardware, one at a time (see TESTING.md)";

const SMOKE_SECONDS: u32 = 30;

/// The command line did not name a task.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0}\n\n{USAGE}")]
pub struct UsageError(String);

fn number(text: &str) -> Result<u32, UsageError> {
    text.parse()
        .map_err(|_| UsageError(format!("`{text}` is not a positive whole number")))
}

/// Parse `cargo xtask` arguments into a task.
pub fn parse(args: &[String]) -> Result<Task, UsageError> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["fmt"] => Ok(Task::Fmt),
        ["clippy"] => Ok(Task::Clippy),
        ["test"] => Ok(Task::Test),
        ["deny"] => Ok(Task::Deny),
        ["machete"] => Ok(Task::Machete),
        ["semver"] => Ok(Task::Semver),
        ["wasm"] => Ok(Task::Wasm),
        ["coverage"] => Ok(Task::Coverage),
        ["mutants"] => Ok(Task::Mutants),
        ["fuzz", target, seconds] => Ok(Task::Fuzz {
            target: (*target).to_owned(),
            seconds: number(seconds)?,
        }),
        ["fuzz-smoke"] => Ok(Task::FuzzSmoke {
            seconds: SMOKE_SECONDS,
        }),
        ["fuzz-smoke", seconds] => Ok(Task::FuzzSmoke {
            seconds: number(seconds)?,
        }),
        ["build"] => Ok(Task::Build),
        ["bench"] => Ok(Task::Bench),
        ["snapshots"] => Ok(Task::Snapshots),
        ["test-repeat", times] => Ok(Task::TestRepeat(number(times)?)),
        ["check"] => Ok(Task::Check),
        ["ci"] => Ok(Task::Ci),
        ["release-check"] => Ok(Task::ReleaseCheck),
        ["deps"] => Ok(Task::Deps),
        ["tools"] => Ok(Task::Tools),
        ["hooks"] => Ok(Task::Hooks),
        ["protect"] => Ok(Task::Protect),
        ["hw-test"] => Ok(Task::HwTest),
        [] => Err(UsageError("no task given".to_owned())),
        other => Err(UsageError(format!("unknown task `{}`", other.join(" ")))),
    }
}

impl Task {
    /// The leaf tasks this task runs, in order.
    #[must_use]
    pub fn leaves(&self) -> Vec<Task> {
        let check = || {
            vec![
                Task::Fmt,
                Task::Clippy,
                Task::Test,
                Task::Deny,
                Task::Machete,
                Task::Semver,
            ]
        };
        match self {
            Task::Check => check(),
            Task::Ci => [
                check(),
                vec![
                    Task::Coverage,
                    Task::FuzzSmoke {
                        seconds: SMOKE_SECONDS,
                    },
                    Task::Build,
                ],
            ]
            .concat(),
            Task::ReleaseCheck => [check(), vec![Task::Build]].concat(),
            leaf => vec![leaf.clone()],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn given_task_lines_when_parsed_then_the_matching_task_is_returned() {
        let cases = [
            ("check", Task::Check),
            (
                "fuzz parse 60",
                Task::Fuzz {
                    target: "parse".into(),
                    seconds: 60,
                },
            ),
            ("fuzz-smoke", Task::FuzzSmoke { seconds: 30 }),
            ("fuzz-smoke 5", Task::FuzzSmoke { seconds: 5 }),
            ("test-repeat 5", Task::TestRepeat(5)),
            ("release-check", Task::ReleaseCheck),
            ("hooks", Task::Hooks),
            ("wasm", Task::Wasm),
            ("protect", Task::Protect),
            ("hw-test", Task::HwTest),
        ]
        .map(|(line, task)| (line, Ok(task)));
        assert_eq!(
            cases.clone().map(|(line, _)| (line, parse(&words(line)))),
            cases
        );
    }

    #[test]
    fn given_bad_task_lines_when_parsed_then_a_usage_error_explains_why() {
        let explained = ["", "launch", "test-repeat many", "fuzz parse", "check now"]
            .map(|line| parse(&words(line)).is_err_and(|err| err.to_string().contains("usage")));
        assert_eq!(explained, [true; 5]);
    }

    #[test]
    fn given_ci_when_expanded_then_it_contains_every_check_task_first() {
        let ci = Task::Ci.leaves();
        assert_eq!(
            ci.get(..Task::Check.leaves().len()),
            Some(Task::Check.leaves().as_slice())
        );
        assert!(ci.contains(&Task::Coverage) && ci.contains(&Task::Build));
    }
}
