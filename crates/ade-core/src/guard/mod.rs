mod docker;
pub mod foreign;
mod migration;
pub(crate) mod on_github;
pub(crate) mod on_server;
mod push;
pub(crate) mod rollout;
mod seen;
mod unwrapped;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

use crate::shell_steps::{Step, steps};
use crate::wish::Act;
use crate::wish::call::Call;

use unwrapped::{Inner, begin, inner, last_part, setting};

const DEEPEST: usize = 8;
const SETS_A_NAME: [&str; 5] = ["export", "declare", "typeset", "readonly", "local"];
const ENDS_A_PART: [char; 9] = [';', '&', '|', '\n', '(', ')', '`', '{', '}'];

static IS_ON: AtomicBool = AtomicBool::new(true);

pub fn turn(on: bool) {
    IS_ON.store(on, Ordering::SeqCst);
}

pub fn is_on() -> bool {
    IS_ON.load(Ordering::SeqCst)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Foreign,
    Server,
    Final,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guard {
    pub kind: Kind,
    pub act: Act,
}

impl Guard {
    fn of(kind: Kind) -> impl Fn(Act) -> Self {
        move |act| Self { kind, act }
    }
}

type Settings = HashMap<String, String>;

pub fn asks(command: &str, own_branch: Option<&str>) -> Option<Guard> {
    let mut reader = Reader {
        own_branch,
        settings: Settings::new(),
        depth: 0,
    };
    reader.whole(command)
}

struct Reader<'a> {
    own_branch: Option<&'a str>,
    settings: Settings,
    depth: usize,
}

impl Reader<'_> {
    fn whole(&mut self, command: &str) -> Option<Guard> {
        if self.depth == DEEPEST {
            return None;
        }
        self.depth += 1;
        let mut most: Option<Guard> = None;
        for step in steps(command).unwrap_or_else(|| roughly(command)) {
            let Some(found) = self.step(&step) else {
                continue;
            };
            if most.as_ref().is_none_or(|known| found.kind > known.kind) {
                most = Some(found);
            }
        }
        self.depth -= 1;
        most
    }

    fn step(&mut self, step: &Step) -> Option<Guard> {
        let words = self.known(&step.words);
        let begun = begin(&words);
        for (name, value) in begun.settings {
            self.settings.insert(name.to_owned(), value.to_owned());
        }
        let (program, all) = begun.words.split_first()?;
        let program = last_part(program);
        if SETS_A_NAME.contains(&program) {
            for (name, value) in all.iter().filter_map(|word| setting(word)) {
                self.settings.insert(name.to_owned(), value.to_owned());
            }
            return None;
        }
        let call = Call { program, all };
        match inner(call, &step.given) {
            Inner::Script(script) => self.whole(&script),
            Inner::Words(words) => self.step(&Step::of(words)),
            Inner::Itself => self.judged(call, &step.given),
        }
    }

    fn known(&self, words: &[String]) -> Vec<String> {
        let mut known = Vec::with_capacity(words.len());
        for word in words {
            let name = word.strip_prefix('$').map(|name| {
                let braced = name.strip_prefix('{');
                braced
                    .and_then(|name| name.strip_suffix('}'))
                    .unwrap_or(name)
            });
            match name.and_then(|name| self.settings.get(name)) {
                Some(value) => known.extend(value.split_whitespace().map(str::to_owned)),
                None => known.push(word.clone()),
            }
        }
        known
    }

    fn judged(&self, call: Call<'_>, given: &[String]) -> Option<Guard> {
        if call.has(&["--help"]) {
            return None;
        }
        let cannot_be_undone = on_github::act(call)
            .or_else(|| docker::act(call))
            .or_else(|| push::act(call, self.own_branch));
        let elsewhere = || {
            on_server::act(call, given)
                .or_else(|| rollout::act(call))
                .or_else(|| migration::act(call, &self.settings))
        };
        cannot_be_undone
            .map(Guard::of(Kind::Final))
            .or_else(|| elsewhere().map(Guard::of(Kind::Server)))
    }
}

fn roughly(command: &str) -> Vec<Step> {
    let parts = command.split(ENDS_A_PART).map(|part| {
        let words = part.split_whitespace();
        let words = words.map(|word| word.trim_matches(['"', '\'']).to_owned());
        words.collect::<Vec<String>>()
    });
    let said = parts.filter(|words| !words.is_empty());
    said.map(|words| Step::of(&words)).collect()
}
