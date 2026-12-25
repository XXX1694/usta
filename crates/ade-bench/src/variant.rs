use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail};

use crate::trials::Trials;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variant {
    pub name: String,
    pub host: Option<PathBuf>,
    pub trials: Vec<String>,
}

impl Variant {
    pub fn named(name: &str, before: Option<&Path>) -> Result<Self> {
        let (kind, trials) = name.split_once(':').unwrap_or((name, ""));
        let host = match kind {
            "bare" => None,
            "before" => Some(
                before
                    .context("the variant before needs --before <ade-bench of the old commit>")?
                    .to_path_buf(),
            ),
            "after" => Some(std::env::current_exe().context("finding this program")?),
            other => bail!("unknown variant {other}: use bare, before or after"),
        };
        let trials: Vec<String> = trials
            .split('+')
            .filter(|trial| !trial.is_empty())
            .map(str::to_owned)
            .collect();
        if kind == "after" {
            Trials::named(trials.clone())?;
        }
        if host.is_none() && !trials.is_empty() {
            bail!("a bare agent has nothing to try out");
        }
        Ok(Self {
            name: name.to_owned(),
            host,
            trials,
        })
    }

    pub fn folder_name(&self) -> String {
        self.name.replace([':', '+'], "-")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trial_belongs_to_the_harness_of_today() {
        let tried = Variant::named("after:size+small", None).unwrap();
        assert_eq!(tried.trials, ["size", "small"]);
        assert_eq!(tried.folder_name(), "after-size-small");
        assert!(tried.host.is_some());
        assert!(Variant::named("bare:size", None).is_err());
        assert!(Variant::named("after:solo", None).is_err());
        assert!(Variant::named("later", None).is_err());
    }
}
