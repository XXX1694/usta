use std::fs;
use std::path::Path;

use anyhow::{Context as _, Result, bail};

pub const BY_SIZE: &str = "size";
pub const TEAMS: &str = "teams";
pub const MAP: &str = "map";
const LIGHT_WORKER: &str = "light";
const LEAN_WORKER: &str = "lean";
const NO_REVIEW_OF_SMALL: &str = "small";
const PROMISES: &str = "promises";
const EARLY_COMPACTION: &str = "compact";
const KNOWN: [&str; 8] = [
    BY_SIZE,
    TEAMS,
    MAP,
    LIGHT_WORKER,
    LEAN_WORKER,
    NO_REVIEW_OF_SMALL,
    PROMISES,
    EARLY_COMPACTION,
];

const COMPACT_AT: u32 = 200_000;
const WORKER: &str = "implementer";
const REVIEWER: &str = "reviewer";

const REVIEW: &str = "- Ask a fresh reviewer only when two or more workers changed code or the change is risky (money, access, data that can be lost, concurrency). It gets the task";
const REVIEW_OF_LARGE: &str = "- Ask a fresh reviewer only when two or more workers changed code, or when the change is risky (money, access, data that can be lost, concurrency) and has more than 30 changed lines of code outside the tests: `git diff --stat` says how many. A smaller one you judge yourself, line by line, however risky it is. A reviewer gets the task";
const OPUS_LOOKS: &str = "or to review risky code.";
const OPUS_LOOKS_AT_LARGE: &str = "or to review a large risky change.";
const REVIEWER_FOR: &str = "or when the change is risky (";
const REVIEWER_FOR_LARGE: &str = "or when a change of more than 30 lines of code is risky (";

const REPORT: &str = "- Finish with a short report:";
const PROMISES_FIRST: &str = "- Before you finish, open the document that says what is right once more and go through its promises one by one. For each one name the test or the command with the result that shows it holds. A promise nobody has shown goes back to the worker, or you name it as open, and then the work is not done.\n- Finish with a short report:";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trials(Vec<String>);

impl Trials {
    pub fn named(names: Vec<String>) -> Result<Self> {
        if let Some(name) = names.iter().find(|name| !KNOWN.contains(&name.as_str())) {
            bail!("this harness does not know the trial {name}");
        }
        Ok(Self(names))
    }

    pub fn tries(&self, trial: &str) -> bool {
        self.0.iter().any(|known| known == trial)
    }

    pub fn instructions(&self, usual: &str) -> Result<String> {
        let mut text = usual.trim().to_owned();
        if self.tries(NO_REVIEW_OF_SMALL) {
            text = instead(&text, REVIEW, REVIEW_OF_LARGE)?;
            text = instead(&text, OPUS_LOOKS, OPUS_LOOKS_AT_LARGE)?;
        }
        if self.tries(PROMISES) {
            text = instead(&text, REPORT, PROMISES_FIRST)?;
        }
        Ok(text)
    }

    pub fn equip(&self, repo: &Path) -> Result<()> {
        let worker = |line: &str| {
            let told = format!("model: sonnet\n{line}");
            in_agent(repo, WORKER, "model: sonnet", &told)
        };
        if self.tries(LIGHT_WORKER) {
            worker("effort: medium")?;
        }
        if self.tries(LEAN_WORKER) {
            worker("tools: Bash, Read, Edit, Write")?;
        }
        if self.tries(NO_REVIEW_OF_SMALL) {
            in_agent(repo, REVIEWER, REVIEWER_FOR, REVIEWER_FOR_LARGE)?;
        }
        Ok(())
    }

    pub fn flags(&self) -> Vec<String> {
        if self.tries(EARLY_COMPACTION) {
            vec!["--autocompact".to_owned(), COMPACT_AT.to_string()]
        } else {
            Vec::new()
        }
    }
}

fn instead(text: &str, usual: &str, tried: &str) -> Result<String> {
    if !text.contains(usual) {
        bail!("the harness no longer says {usual:?}, the trial has to be written anew");
    }
    Ok(text.replacen(usual, tried, 1))
}

fn in_agent(repo: &Path, name: &str, usual: &str, tried: &str) -> Result<()> {
    let file = repo.join(format!(".claude/agents/{name}.md"));
    if !file.is_file() {
        return Ok(());
    }
    let text = fs::read_to_string(&file).with_context(|| format!("reading {file:?}"))?;
    fs::write(&file, instead(&text, usual, tried)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORCHESTRATOR: &str = include_str!("../../ade-host/src/launch/orchestrator.txt");
    const BY_SIZE_TEXT: &str = include_str!("../../ade-host/src/launch/by-size.txt");
    const IMPLEMENTER_FILE: &str = include_str!("../../ade-project/library/agents/implementer.md");
    const REVIEWER_FILE: &str = include_str!("../../ade-project/library/agents/reviewer.md");

    fn trials(names: &[&str]) -> Trials {
        Trials::named(names.iter().map(|name| (*name).to_owned()).collect()).unwrap()
    }

    #[test]
    fn without_a_trial_the_harness_says_what_it_always_says() {
        let none = Trials::default();
        for text in [ORCHESTRATOR, BY_SIZE_TEXT] {
            assert_eq!(none.instructions(text).unwrap(), text.trim());
        }
        assert!(none.flags().is_empty());
    }

    #[test]
    fn every_trial_of_the_instructions_fits_both_ways_of_leading() {
        for text in [ORCHESTRATOR, BY_SIZE_TEXT] {
            let small = trials(&["small"]).instructions(text).unwrap();
            assert!(small.contains("more than 30 changed lines"));
            assert!(!small.contains(OPUS_LOOKS));
            let both = trials(&["small", "promises"]).instructions(text).unwrap();
            assert!(both.contains("promises one by one"));
            assert_eq!(both.lines().count(), text.trim().lines().count() + 1);
        }
    }

    #[test]
    fn a_trial_changes_only_the_agent_it_is_about() {
        let repo = tempfile::tempdir().unwrap();
        let agents = repo.path().join(".claude/agents");
        fs::create_dir_all(&agents).unwrap();
        let read = |name: &str| fs::read_to_string(agents.join(name)).unwrap();
        fs::write(agents.join("implementer.md"), IMPLEMENTER_FILE).unwrap();
        fs::write(agents.join("reviewer.md"), REVIEWER_FILE).unwrap();
        trials(&["light"]).equip(repo.path()).unwrap();
        assert!(read("implementer.md").contains("model: sonnet\neffort: medium\n---"));
        assert_eq!(read("reviewer.md"), REVIEWER_FILE);
        trials(&["small"]).equip(repo.path()).unwrap();
        assert!(read("reviewer.md").contains("more than 30 lines of code is risky (money"));
    }

    #[test]
    fn a_trial_nobody_wrote_is_refused_and_an_early_compaction_is_a_flag() {
        assert!(Trials::named(vec!["faster".to_owned()]).is_err());
        assert_eq!(trials(&["compact"]).flags(), ["--autocompact", "200000"]);
        assert!(instead("one", "two", "three").is_err());
    }
}
