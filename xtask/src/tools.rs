//! The pinned tool manifest (`xtask/tools.toml`) and the install steps it implies.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::cmd::{Cmd, Step};

/// Tool name to exact version.
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct Tools {
    tools: BTreeMap<String, String>,
}

/// A task needs a tool the manifest does not pin.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("xtask/tools.toml has no version for `{0}`")]
pub struct Unpinned(String);

impl Tools {
    pub fn parse(manifest: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(manifest)
    }

    pub fn names(&self) -> BTreeSet<&str> {
        self.tools.keys().map(String::as_str).collect()
    }

    /// `cargo binstall` steps for exactly the pinned versions of `names`.
    pub fn install(&self, names: &BTreeSet<&str>) -> Result<Vec<Step>, Unpinned> {
        names
            .iter()
            .map(|&name| {
                self.tools
                    .get(name)
                    .map(|version| {
                        Cmd::cargo(&[
                            "binstall",
                            "--no-confirm",
                            "--locked",
                            "--disable-telemetry",
                        ])
                        .args([format!("{name}@={version}")])
                        .step()
                    })
                    .ok_or_else(|| Unpinned(name.to_owned()))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_pinned_tool_when_installed_then_binstall_gets_the_exact_version() {
        let tools =
            Tools::parse("[tools]\ncargo-nextest = \"1.2.3\"").map_err(|err| err.to_string());
        let steps = tools.map(|tools| tools.install(&BTreeSet::from(["cargo-nextest"])));
        let Ok(Ok(steps)) = steps else {
            panic!("manifest should parse and pin cargo-nextest: {steps:?}");
        };
        assert!(
            matches!(steps.as_slice(), [Step::Run(cmd)] if cmd.args.last().is_some_and(|spec| spec == "cargo-nextest@=1.2.3"))
        );
    }

    #[test]
    fn given_an_unpinned_tool_when_installed_then_the_plan_is_refused() {
        let tools = Tools::parse("[tools]").map_err(|err| err.to_string());
        assert_eq!(
            tools.map(|tools| tools.install(&BTreeSet::from(["cargo-mutants"]))),
            Ok(Err(Unpinned("cargo-mutants".into())))
        );
    }
}
