mod devices;
mod errand;
mod face;
mod git;
mod mend;
mod phrase;
mod project;
mod report;
mod server;
mod signing;
mod stage;
mod storage;
mod trusting;
mod way_back;
mod worktree;

pub(crate) use devices::{Around, about_lack};
pub(crate) use errand::Errand;
pub(crate) use face::{Notice, sign_in_a_list};
pub(crate) use git::{
    Doing, about_an_address, about_git, leads_nowhere, ran_out_of_time, resolve_the_merge,
};
pub(crate) use mend::{Mend, Pane};
pub(crate) use phrase::{Phrase, Phrased};
pub(crate) use project::{
    about_concern, about_ground, about_place, about_scenarios, about_usta_file,
};
pub(crate) use server::{
    about_a_copy_at_rest, about_an_app_at_rest, about_an_app_that_never_ran, about_an_ended_app,
};
pub(crate) use stage::alone;
pub(crate) use storage::{
    MISLED, ONE_UNHEARD, STUMBLE, UNGUARDED, about_a_changed_address, about_a_hurt_history,
    about_a_stray, about_a_stumble, about_deafness, about_history, about_one_unheard, about_outage,
    about_settings, about_unguarded_time,
};
pub(crate) use trusting::{Goes, Stranger, ask as ask_to_trust};
pub(crate) use worktree::{
    FULL, about_a_changed_worktree, about_a_collision, about_conflict, about_neighbour,
    about_spare_worktrees, about_worktree,
};

use ade_git::Passing;
use gpui_kit::assets::IconName;

use crate::trouble::Told;
use ade_core::veil::without_credentials;

#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    pub(crate) name: &'static str,
    headline: Phrase,
    advice: Phrase,
    pub(crate) sign: IconName,
    pub(crate) waits: bool,
    pub(crate) main: Option<Mend>,
    pub(crate) also: Option<Mend>,
    pub(crate) raw: Option<String>,
    pub(crate) command: Option<String>,
    pub(crate) passing: Option<Passing>,
    pub(crate) is_private: bool,
}

impl Fault {
    pub(crate) fn new(
        name: &'static str,
        sign: IconName,
        headline: impl Phrased,
        advice: impl Phrased,
    ) -> Self {
        Self {
            name,
            headline: headline.phrase(),
            advice: advice.phrase(),
            sign,
            waits: true,
            main: None,
            also: None,
            raw: None,
            command: None,
            passing: None,
            is_private: false,
        }
    }

    pub(crate) fn mended_by(self, main: Mend) -> Self {
        self.maybe(Some(main))
    }

    pub(crate) fn or_by(mut self, also: Mend) -> Self {
        self.also = Some(also);
        self
    }

    pub(crate) fn maybe(mut self, main: Option<Mend>) -> Self {
        self.command = main.as_ref().and_then(Mend::line).or(self.command);
        self.main = main;
        self
    }

    pub(crate) fn maybe_also(mut self, also: Option<Mend>) -> Self {
        self.also = also;
        self
    }

    pub(crate) fn said(mut self, raw: impl Into<String>) -> Self {
        let raw = without_credentials(&raw.into());
        self.raw = Some(raw).filter(|raw| !raw.trim().is_empty());
        self
    }

    pub(crate) fn shows_the_work(mut self) -> Self {
        self.is_private = true;
        self
    }

    pub(crate) fn by_command(mut self, command: &str) -> Self {
        self.command = Some(command.to_owned());
        self
    }

    pub(crate) fn passing(mut self, passing: Option<Passing>) -> Self {
        self.passing = passing;
        self
    }

    pub(crate) fn quiet(mut self) -> Self {
        self.waits = false;
        self
    }

    pub fn headline(&self) -> String {
        self.headline.say()
    }

    pub fn advice(&self) -> String {
        self.advice.say()
    }

    pub(crate) fn told(&self) -> Told {
        Told::new(self.headline(), self.advice())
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
    use ade_words::{Tongue, here};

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
        for tongue in Tongue::ALL {
            let _here = here(tongue);
            hold_here_for(faults);
        }
    }

    fn hold_here_for(faults: &[Fault]) {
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
            for mend in fault.main.iter().chain(&fault.also) {
                if let Some(line) = mend.line() {
                    assert_eq!(
                        fault.command(),
                        Some(line.as_str()),
                        "what runs stands before the press: {headline}"
                    );
                }
            }
            let words = format!("{headline} {advice}").to_lowercase();
            for word in MACHINERY {
                assert!(!words.contains(word), "\"{word}\" in: {words}");
            }
        }
    }
}
