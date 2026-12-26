use ade_words as say;

use super::standing::Standing;
use super::{Ended, Proof, ProvenCheck, SeenOnDevice};
use crate::asked::revealed;
use crate::wish::{self, Act};

const MISSING: [&str; 2] = ["No such file", "not found"];
const LONGEST: usize = 60;
const MINUTE: u64 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Proven,
    Open,
    Unable,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub tone: Tone,
    pub line: String,
}

impl Evidence {
    pub fn without_what_came_after(self) -> Self {
        let first = self
            .line
            .split_once(". ")
            .map(|(first, _)| format!("{first}."));
        Self {
            line: first.unwrap_or(self.line),
            tone: self.tone,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WhichChecks {
    Tests,
    One(String),
    Several,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Name {
    Tests,
    SomeTests,
    CodeCheck,
    SomeCode,
    Build,
    SomeOfTheBuild,
    Own(String),
    Typed(String),
}

fn cut(text: &str) -> String {
    let text = revealed(text);
    let mut letters = text.chars();
    let kept: String = letters.by_ref().take(LONGEST).collect();
    match letters.next() {
        Some(_) => format!("{}…", kept.trim_end()),
        None => kept,
    }
}

fn capital(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(char::to_uppercase);
    first.into_iter().flatten().chain(letters).collect()
}

impl Name {
    fn of(check: &ProvenCheck) -> Self {
        if check.is_all_the_tests() {
            return Name::Tests;
        }
        if !check.name.is_empty() {
            return Name::Own(cut(&check.name));
        }
        match wish::of(&check.command).acts() {
            [Act::Test] if check.is_part => Name::SomeTests,
            [Act::Test] => Name::Tests,
            [Act::CheckCode] if check.is_part => Name::SomeCode,
            [Act::CheckCode] => Name::CodeCheck,
            [Act::Build] if check.is_part => Name::SomeOfTheBuild,
            [Act::Build] => Name::Build,
            _ => Name::Typed(cut(&check.command)),
        }
    }

    fn said(&self) -> String {
        match self {
            Name::Tests => say::proof::tests().to_owned(),
            Name::SomeTests => say::proof::some_tests().to_owned(),
            Name::CodeCheck => say::proof::code_check().to_owned(),
            Name::SomeCode => say::proof::some_code().to_owned(),
            Name::Build => say::proof::build().to_owned(),
            Name::SomeOfTheBuild => say::proof::some_of_the_build().to_owned(),
            Name::Own(name) | Name::Typed(name) => name.clone(),
        }
    }
}

fn which(names: &[Name]) -> Option<WhichChecks> {
    Some(match names {
        [] => return None,
        [Name::Tests] => WhichChecks::Tests,
        [Name::Typed(_)] | [_, _, ..] => WhichChecks::Several,
        [only] => WhichChecks::One(only.said()),
    })
}

fn listed(names: &[Name]) -> String {
    let said: Vec<String> = names.iter().map(Name::said).collect();
    match said.as_slice() {
        [rest @ .., last] if !rest.is_empty() => say::proof::and(rest.join(", "), last),
        said => said.concat(),
    }
}

fn passed(names: &[Name]) -> Option<String> {
    Some(match names {
        [] => return None,
        [Name::Tests] => say::proof::tests_passed().to_owned(),
        [Name::SomeTests] => say::proof::some_tests_passed().to_owned(),
        [only] => say::proof::one_passed(capital(&only.said())),
        many => say::proof::many_passed(capital(&listed(many))),
    })
}

fn failed(names: &[Name]) -> Option<String> {
    Some(match names {
        [] => return None,
        [Name::Tests] => say::proof::tests_failed().to_owned(),
        [Name::SomeTests] => say::proof::some_tests_failed().to_owned(),
        [only] => say::proof::one_failed(capital(&only.said())),
        many => say::proof::many_failed(capital(&listed(many))),
    })
}

fn names_beside<'a>(checks: impl Iterator<Item = &'a ProvenCheck>, holding: &[Name]) -> Vec<Name> {
    let mut names = Vec::new();
    for check in checks {
        let name = match Name::of(check) {
            name if holding.contains(&name) => Name::Typed(cut(&check.command)),
            name => name,
        };
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

fn why(reason: &str) -> String {
    match MISSING.iter().any(|sign| reason.contains(sign)) {
        true => say::proof::no_program().to_owned(),
        false => cut(reason),
    }
}

fn unable(check: &ProvenCheck) -> String {
    let name = Name::of(check);
    let said = capital(&name.said());
    match (&check.ended, name) {
        (Some(Ended::NoTests), _) => say::proof::no_test_ran().to_owned(),
        (Some(Ended::NotStarted(reason)), Name::Tests | Name::SomeTests) => {
            say::proof::tests_did_not_start(why(reason))
        }
        (Some(Ended::NotStarted(reason)), _) => say::proof::did_not_start(said, why(reason)),
        (Some(Ended::TooLong(seconds)), Name::Tests) => {
            say::proof::tests_too_long(minutes(*seconds))
        }
        (Some(Ended::TooLong(seconds)), _) => say::proof::too_long(said, minutes(*seconds)),
        (Some(Ended::LeftOut), name) => say::proof::left_out(name.said()),
        _ => say::proof::stopped().to_owned(),
    }
}

fn minutes(seconds: u64) -> usize {
    usize::try_from((seconds / MINUTE).max(1)).unwrap_or(usize::MAX)
}

fn sentences(parts: impl IntoIterator<Item = Option<String>>) -> String {
    parts.into_iter().flatten().collect::<Vec<_>>().join(" ")
}

impl ProvenCheck {
    pub fn tone(&self) -> Tone {
        match self.passed {
            true if self.is_outdated || self.is_only_a_part() => Tone::Open,
            true => Tone::Proven,
            false if self.is_failed() => Tone::Failed,
            false => Tone::Unable,
        }
    }

    pub fn said(&self) -> String {
        capital(&Name::of(self).said())
    }
}

impl SeenOnDevice {
    pub fn tone(&self) -> Tone {
        match self.passed {
            Some(false) => Tone::Failed,
            Some(true) if !self.is_outdated => Tone::Proven,
            _ => Tone::Open,
        }
    }
}

impl Standing<'_> {
    fn names_that_hold(&self) -> Vec<Name> {
        names_beside(self.holds.iter().copied(), &[])
    }

    fn names_that_fell(&self, holding: &[Name]) -> Vec<Name> {
        let fell = self.troubled.iter().copied();
        names_beside(fell.filter(|check| check.is_failed()), holding)
    }
}

impl Proof {
    fn was_seen(&self) -> bool {
        let holds = |seen: &SeenOnDevice| seen.passed == Some(true) && !seen.is_outdated;
        self.seen.iter().any(holds)
    }

    pub fn which_hold(&self) -> Option<WhichChecks> {
        which(&self.standing().names_that_hold())
    }

    pub fn which_fell(&self) -> Option<WhichChecks> {
        let standing = self.standing();
        which(&standing.names_that_fell(&standing.names_that_hold()))
    }

    pub(super) fn checks_said(&self) -> Option<String> {
        let standing = self.standing();
        let holding = standing.names_that_hold();
        failed(&standing.names_that_fell(&holding)).or_else(|| passed(&holding))
    }

    pub fn evidence(&self) -> Option<Evidence> {
        if self.changes.is_empty() {
            return None;
        }
        let standing = self.standing();
        let holding = standing.names_that_hold();
        let holds = passed(&holding);
        let troubled = || standing.troubled.iter().copied();
        let fell = failed(&standing.names_that_fell(&holding));
        let fell_there = self.seen.iter().any(|seen| seen.passed == Some(false));
        let there = fell_there.then(|| say::proof::failed_on_a_device().to_owned());
        if fell.is_some() || there.is_some() {
            return Some(Evidence {
                tone: Tone::Failed,
                line: sentences([fell, there, holds]),
            });
        }
        if let Some(check) = troubled().next() {
            return Some(Evidence {
                tone: Tone::Unable,
                line: sentences([Some(unable(check)), holds]),
            });
        }
        let open = |line| Evidence {
            tone: Tone::Open,
            line,
        };
        let was_seen = self.was_seen();
        let Some(holds) = holds else {
            let stale = standing.stale.iter().copied();
            let before = passed(&names_beside(stale.filter(|check| check.passed), &[]));
            return Some(open(match (before, was_seen) {
                (Some(before), _) => say::proof::passed_before(before),
                (None, true) => say::proof::only_seen().to_owned(),
                (None, false) => say::proof::nothing_ran().to_owned(),
            }));
        };
        if !standing.stale.is_empty() {
            let stale = names_beside(standing.stale.iter().copied(), &holding);
            let stale = say::proof::not_run_since(listed(&stale));
            return Some(open(sentences([Some(holds), Some(stale)])));
        }
        if !standing.parts.is_empty() {
            let rest = say::proof::rest_was_not_run().to_owned();
            return Some(open(sentences([Some(holds), Some(rest)])));
        }
        if self.is_proven() {
            let rest = match was_seen {
                true => say::proof::seen_on_a_device(),
                false => say::proof::nothing_changed(),
            };
            return Some(Evidence {
                tone: Tone::Proven,
                line: sentences([Some(holds), Some(rest.to_owned())]),
            });
        }
        let rest = match self.shared {
            true => say::proof::another_session(),
            false => say::proof::screen_not_seen(),
        };
        Some(open(sentences([Some(holds), Some(rest.to_owned())])))
    }
}
