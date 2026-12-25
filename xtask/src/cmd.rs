//! One command to run, built by value, plus the plan step that wraps it.

use std::fmt;
use std::path::PathBuf;

/// Whether a failing command stops the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    Fail,
    Report,
}

/// A program invocation with its arguments, extra environment and optional stdout file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cmd {
    pub program: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub stdout: Option<PathBuf>,
    pub gate: Gate,
}

/// One entry of a plan: run a command, or say why something is skipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Run(Cmd),
    Skip { what: String, why: String },
}

impl Cmd {
    pub fn new(program: &str, args: &[&str]) -> Self {
        Self {
            program: program.to_owned(),
            args: args.iter().map(|&arg| arg.to_owned()).collect(),
            env: Vec::new(),
            stdout: None,
            gate: Gate::Fail,
        }
    }

    pub fn cargo(args: &[&str]) -> Self {
        Self::new("cargo", args)
    }

    #[must_use]
    pub fn args<I: IntoIterator<Item = String>>(self, extra: I) -> Self {
        Self {
            args: self.args.into_iter().chain(extra).collect(),
            ..self
        }
    }

    #[must_use]
    pub fn arg_if(self, condition: bool, arg: &str) -> Self {
        self.args(condition.then(|| arg.to_owned()))
    }

    #[must_use]
    pub fn env(self, key: &str, value: &str) -> Self {
        Self {
            env: self
                .env
                .into_iter()
                .chain([(key.to_owned(), value.to_owned())])
                .collect(),
            ..self
        }
    }

    #[must_use]
    pub fn env_if(self, condition: bool, key: &str, value: &str) -> Self {
        if condition {
            self.env(key, value)
        } else {
            self
        }
    }

    #[must_use]
    pub fn stdout_to(self, path: &str) -> Self {
        Self {
            stdout: Some(PathBuf::from(path)),
            ..self
        }
    }

    #[must_use]
    pub fn report_only(self) -> Self {
        Self {
            gate: Gate::Report,
            ..self
        }
    }

    pub fn step(self) -> Step {
        Step::Run(self)
    }
}

impl Step {
    pub fn skip(what: &str, why: &str) -> Self {
        Self::Skip {
            what: what.to_owned(),
            why: why.to_owned(),
        }
    }
}

impl fmt::Display for Cmd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let words = self
            .env
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .chain([self.program.clone()])
            .chain(self.args.iter().cloned())
            .collect::<Vec<_>>()
            .join(" ");
        match &self.stdout {
            Some(path) => write!(f, "{words} > {}", path.display()),
            None => f.write_str(&words),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_command_with_env_and_redirect_when_displayed_then_it_reads_like_a_shell_line() {
        let cmd = Cmd::cargo(&["test"])
            .env("A", "1")
            .arg_if(true, "--locked")
            .stdout_to("out.txt");
        assert_eq!(cmd.to_string(), "A=1 cargo test --locked > out.txt");
    }

    #[test]
    fn given_a_false_condition_when_an_optional_arg_is_added_then_it_is_left_out() {
        assert_eq!(
            Cmd::cargo(&["build"]).arg_if(false, "--release").args,
            vec!["build"]
        );
    }
}
