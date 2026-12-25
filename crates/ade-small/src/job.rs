use std::time::Duration;

use ade_core::veil::without_keys;

use crate::tidy;

const MOST_FOR_A_TITLE: usize = 2_000;
const MOST_FOR_A_COMMIT: usize = 12_000;
const MOST_FOR_A_SUMMARY: usize = 6_000;

const TITLE: &str = "Name the task of this message in at most eight words, in the language of the message. Answer with the name alone: no quotes, no full stop, no explanation.";
const COMMIT: &str = "Write a Git commit message in English for this diff. The first line is an imperative of at most 72 characters without a full stop. Add up to five short lines after an empty line only when the first line cannot say why. Answer with the message alone.";
const SUMMARY: &str = "Say in at most two short sentences what was done in this work and what is left, in the language of the text. State only what the text says. Answer with the sentences alone.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Job {
    Title(String),
    Commit(String),
    Summary(String),
}

impl Job {
    pub fn title(message: &str) -> Self {
        Self::Title(first(&without_keys(message), MOST_FOR_A_TITLE))
    }

    pub fn commit(files: &str, diff: &str) -> Self {
        let whole = without_keys(&format!("{files}\n\n{diff}"));
        Self::Commit(first(&whole, MOST_FOR_A_COMMIT))
    }

    pub fn summary(answers: &[&str]) -> Self {
        let whole = without_keys(&answers.join("\n\n"));
        Self::Summary(last(&whole, MOST_FOR_A_SUMMARY))
    }

    pub fn patience(&self) -> Duration {
        Duration::from_secs(match self {
            Job::Title(_) => 8,
            Job::Commit(_) => 15,
            Job::Summary(_) => 20,
        })
    }

    pub fn text(&self) -> &str {
        match self {
            Job::Title(text) | Job::Commit(text) | Job::Summary(text) => text,
        }
    }

    pub(crate) fn asks_for(&self) -> &'static str {
        match self {
            Job::Title(_) => TITLE,
            Job::Commit(_) => COMMIT,
            Job::Summary(_) => SUMMARY,
        }
    }

    pub(crate) fn tidy(&self, told: &str) -> Option<String> {
        match self {
            Job::Title(_) => tidy::title(told),
            Job::Commit(_) => tidy::commit(told),
            Job::Summary(_) => tidy::summary(told),
        }
    }
}

fn first(text: &str, most: usize) -> String {
    text.chars().take(most).collect()
}

fn last(text: &str, most: usize) -> String {
    let spare = text.chars().count().saturating_sub(most);
    text.chars().skip(spare).collect()
}
