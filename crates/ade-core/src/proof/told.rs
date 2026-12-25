use ade_words as say;

use super::{Ended, Proof, ProvenCheck, SeenOnDevice};
use crate::asked::revealed;
use crate::wish::{self, Act};

const TESTS: [&str; 2] = ["test", "tests"];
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

#[derive(Clone, Debug, PartialEq, Eq)]
enum Name {
    Tests,
    CodeCheck,
    Build,
    Own(String),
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
        if TESTS.contains(&check.name.as_str()) {
            return Name::Tests;
        }
        if !check.name.is_empty() {
            return Name::Own(cut(&check.name));
        }
        match wish::of(&check.command).acts() {
            [Act::Test] => Name::Tests,
            [Act::CheckCode] => Name::CodeCheck,
            [Act::Build] => Name::Build,
            _ => Name::Own(cut(&check.command)),
        }
    }

    fn said(&self) -> String {
        match self {
            Name::Tests => say::proof::tests().to_owned(),
            Name::CodeCheck => say::proof::code_check().to_owned(),
            Name::Build => say::proof::build().to_owned(),
            Name::Own(name) => name.clone(),
        }
    }
}

fn names<'a>(checks: impl Iterator<Item = &'a ProvenCheck>) -> Vec<Name> {
    let mut names = Vec::new();
    for name in checks.map(Name::of) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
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
        [only] => say::proof::one_passed(capital(&only.said())),
        many => say::proof::many_passed(capital(&listed(many))),
    })
}

fn failed(names: &[Name]) -> Option<String> {
    Some(match names {
        [] => return None,
        [Name::Tests] => say::proof::tests_failed().to_owned(),
        [only] => say::proof::one_failed(capital(&only.said())),
        many => say::proof::many_failed(capital(&listed(many))),
    })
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
        (Some(Ended::NotStarted(reason)), Name::Tests) => {
            say::proof::tests_did_not_start(why(reason))
        }
        (Some(Ended::NotStarted(reason)), _) => say::proof::did_not_start(said, why(reason)),
        (Some(Ended::TooLong(seconds)), Name::Tests) => {
            say::proof::tests_too_long(minutes(*seconds))
        }
        (Some(Ended::TooLong(seconds)), _) => say::proof::too_long(said, minutes(*seconds)),
        (Some(Ended::LeftOut), _) => say::proof::left_out(said),
        _ => say::proof::stopped().to_owned(),
    }
}

fn minutes(seconds: u64) -> usize {
    usize::try_from(seconds.div_ceil(MINUTE).max(1)).unwrap_or(usize::MAX)
}

fn sentences(parts: impl IntoIterator<Item = Option<String>>) -> String {
    parts.into_iter().flatten().collect::<Vec<_>>().join(" ")
}

impl ProvenCheck {
    pub fn tone(&self) -> Tone {
        match self.passed {
            true if self.is_outdated => Tone::Open,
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

impl Proof {
    fn all(&self) -> impl Iterator<Item = &ProvenCheck> {
        self.checks.iter().chain(&self.ran)
    }

    fn was_seen(&self) -> bool {
        let holds = |seen: &SeenOnDevice| seen.passed == Some(true) && !seen.is_outdated;
        self.seen.iter().any(holds)
    }

    pub fn evidence(&self) -> Option<Evidence> {
        if self.changes.is_empty() {
            return None;
        }
        let holds = passed(&names(self.all().filter(|check| check.holds())));
        let fell = failed(&names(self.all().filter(|check| check.is_failed())));
        let fell_there = self.seen.iter().any(|seen| seen.passed == Some(false));
        let there = fell_there.then(|| say::proof::failed_on_a_device().to_owned());
        if fell.is_some() || there.is_some() {
            return Some(Evidence {
                tone: Tone::Failed,
                line: sentences([fell, there, holds]),
            });
        }
        if let Some(check) = self.all().find(|check| check.is_cut_short()) {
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
            let before = passed(&names(self.all()));
            return Some(open(match (before, was_seen) {
                (Some(before), _) => say::proof::passed_before(before),
                (None, true) => say::proof::only_seen().to_owned(),
                (None, false) => say::proof::nothing_ran().to_owned(),
            }));
        };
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
