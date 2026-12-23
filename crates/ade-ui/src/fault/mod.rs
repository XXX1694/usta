mod devices;
mod errand;
mod face;
mod git;
mod mend;
mod project;
mod report;
mod server;
mod stage;
mod storage;
mod strip;
mod worktree;

pub(crate) use devices::{Around, about_lack};
pub(crate) use errand::Errand;
pub(crate) use face::{Notice, sign_in_a_list};
pub(crate) use git::{Doing, about_git};
pub(crate) use mend::{Mend, Pane};
pub(crate) use project::{about_concern, about_ground, about_place, about_usta_file};
pub(crate) use server::{about_an_app_at_rest, about_an_app_that_never_ran, about_an_ended_app};
pub(crate) use stage::alone;
pub(crate) use storage::{
    about_a_stray, about_deafness, about_history, about_outage, about_settings,
};
pub(crate) use strip::strip;
pub(crate) use worktree::{about_conflict, about_neighbour, about_worktree};

use gpui_kit::assets::IconName;

use crate::trouble::Told;

#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    pub(crate) name: &'static str,
    pub(crate) told: Told,
    pub(crate) sign: IconName,
    pub(crate) waits: bool,
    pub(crate) main: Option<Mend>,
    pub(crate) also: Option<Mend>,
    pub(crate) raw: Option<String>,
    pub(crate) command: Option<String>,
}

impl Fault {
    pub(crate) fn new(
        name: &'static str,
        sign: IconName,
        headline: impl Into<String>,
        advice: impl Into<String>,
    ) -> Self {
        Self {
            name,
            told: Told::new(headline, advice),
            sign,
            waits: true,
            main: None,
            also: None,
            raw: None,
            command: None,
        }
    }

    pub(crate) fn mended_by(mut self, main: Mend) -> Self {
        self.main = Some(main);
        self
    }

    pub(crate) fn or_by(mut self, also: Mend) -> Self {
        self.also = Some(also);
        self
    }

    pub(crate) fn maybe(mut self, main: Option<Mend>) -> Self {
        self.main = main;
        self
    }

    pub(crate) fn maybe_also(mut self, also: Option<Mend>) -> Self {
        self.also = also;
        self
    }

    pub(crate) fn said(mut self, raw: impl Into<String>) -> Self {
        self.raw = Some(raw.into()).filter(|raw: &String| !raw.trim().is_empty());
        self
    }

    pub(crate) fn by_command(mut self, command: &str) -> Self {
        self.command = Some(command.to_owned());
        self
    }

    pub(crate) fn quiet(mut self) -> Self {
        self.waits = false;
        self
    }

    pub fn headline(&self) -> &str {
        &self.told.headline
    }

    pub fn advice(&self) -> &str {
        &self.told.advice
    }

    pub fn answer(&self) -> Option<&'static str> {
        self.main.as_ref().map(Mend::label)
    }

    pub fn command(&self) -> Option<&str> {
        self.command.as_deref()
    }

    pub fn details(&self) -> Option<&str> {
        self.raw.as_deref()
    }
}

#[cfg(test)]
pub(crate) mod rules {
    use super::Fault;

    const LONGEST_HEADLINE: usize = 48;
    const LONGEST_ADVICE: usize = 90;
    const MACHINERY: [&str; 8] = [
        "error",
        "failed",
        "hook",
        "stderr",
        "sqlite",
        "os error",
        "exit code",
        "fatal",
    ];

    pub(crate) fn hold_for(faults: &[Fault]) {
        let mut seen = std::collections::HashSet::new();
        for fault in faults {
            let (headline, advice) = (fault.headline(), fault.advice());
            assert!(seen.insert(headline.to_owned()), "twice: {headline}");
            assert!(
                headline.chars().count() <= LONGEST_HEADLINE,
                "too long: {headline}"
            );
            assert!(
                advice.chars().count() <= LONGEST_ADVICE,
                "too long: {advice}"
            );
            assert!(
                !advice.is_empty() && advice.ends_with(['.', ':']),
                "{advice}"
            );
            assert!(!headline.ends_with('.'), "{headline}");
            let words = format!("{headline} {advice}").to_lowercase();
            for word in MACHINERY {
                assert!(!words.contains(word), "\"{word}\" in: {words}");
            }
        }
    }
}
