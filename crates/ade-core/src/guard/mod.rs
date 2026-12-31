mod by_name;
mod docker;
mod downloaded;
pub mod foreign;
mod migration;
mod on_a_phone;
pub(crate) mod on_github;
pub(crate) mod on_server;
mod push;
pub(crate) mod rollout;
mod seen;
mod unwrapped;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

use crate::shell_steps::{Link, SUBSTITUTED, Step, linked};
use crate::wish::Act;
use crate::wish::call::Call;
use crate::wish::ground::{Ground, Place};

use downloaded::Downloaded;
use migration::is_live;
use push::{Standing, goes_to_a_branch};
use unwrapped::{Inner, begin, called, inner, last_part, runs_a_file, setting};

pub use by_name::by_name;
pub use on_a_phone::{ON_A_PHONE, on_a_phone};
pub use push::own_branch;

const DEEPEST: usize = 8;
const FROM_A_FILE: &str = "FROM_A_FILE";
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

pub fn asks(command: &str, place: Place<'_>) -> Option<Guard> {
    let mut reader = Reader {
        own_branch: place.own_branch,
        ground: Ground::of(place),
        is_on_its_branch: true,
        settings: Settings::new(),
        scripts: HashMap::new(),
        downloaded: Downloaded::default(),
        has_read_live: false,
        depth: 0,
    };
    reader.whole(command)
}

struct Reader<'a> {
    own_branch: Option<&'a str>,
    ground: Ground,
    is_on_its_branch: bool,
    settings: Settings,
    scripts: HashMap<String, String>,
    downloaded: Downloaded,
    has_read_live: bool,
    depth: usize,
}

impl Reader<'_> {
    fn whole(&mut self, command: &str) -> Option<Guard> {
        let mut most: Option<Guard> = None;
        let (steps, links) = linked(command).unwrap_or_else(|| roughly(command));
        let mut brought = Vec::with_capacity(steps.len());
        for (step, link) in steps.iter().zip(&links) {
            let settings = &self.settings;
            let known = |words: &[String]| known(settings, words);
            let from_the_net = self.downloaded.runs((step, link), known, &mut brought);
            let itself = self.step(step);
            let Some(found) = from_the_net.or(itself) else {
                continue;
            };
            if most.as_ref().is_none_or(|known| found.kind > known.kind) {
                most = Some(found);
            }
        }
        most
    }

    fn deeper(&mut self, reads: impl FnOnce(&mut Self) -> Option<Guard>) -> Option<Guard> {
        if self.depth == DEEPEST {
            return None;
        }
        self.depth += 1;
        let found = reads(self);
        self.depth -= 1;
        found
    }

    fn step(&mut self, step: &Step) -> Option<Guard> {
        let words = self.known(&step.words);
        self.has_read_live |= words.iter().any(|word| is_a_live_file(word));
        let begun = begin(&words);
        let Some((first, all)) = begun.words.split_first() else {
            self.sets(&begun.settings);
            return None;
        };
        let program = called(first);
        let call = Call { program, all };
        self.keeps_a_script(call, step);
        if self.steers(call) {
            return None;
        }
        let is_for_one = !begun.settings.is_empty() || !begun.passed.is_empty();
        let before = is_for_one.then(|| self.settings.clone());
        self.sets(&begun.settings);
        let from_a_file = begun.passed.contains(&SUBSTITUTED) && self.has_read_live;
        if from_a_file || begun.is_live || begun.passed.iter().any(|word| is_live(word)) {
            self.goes_live();
        }
        let file = runs_a_file(call).unwrap_or(first);
        let found = match self.scripts.remove(plain(file)) {
            Some(script) => self.deeper(|reader| reader.whole(&script)),
            None => match inner(call, &step.given) {
                Inner::Script(script) => self.deeper(|reader| reader.whole(&script)),
                Inner::Words(words) => self.deeper(|reader| reader.step(&Step::of(words))),
                Inner::Itself => self.judged(call, &step.given),
            },
        };
        if let Some(before) = before {
            self.settings = before;
        }
        found
    }

    fn sets(&mut self, settings: &[(&str, &str)]) {
        for (name, value) in settings {
            self.settings
                .insert((*name).to_owned(), (*value).to_owned());
        }
    }

    fn goes_live(&mut self) {
        self.sets(&[(FROM_A_FILE, "production")]);
    }

    fn steers(&mut self, call: Call<'_>) -> bool {
        if let Some(branch) = goes_to_a_branch(call) {
            self.is_on_its_branch = self.own_branch == Some(branch);
            return true;
        }
        match call.program {
            "cd" | "pushd" => {
                let to = call.rest().first().copied();
                self.ground.goes_to(to);
                true
            }
            "source" | "." => {
                let file = call.rest().first().copied().unwrap_or_default();
                if is_live(file) {
                    self.goes_live();
                }
                !self.scripts.contains_key(plain(file))
            }
            program if SETS_A_NAME.contains(&program) => {
                let set: Vec<(&str, &str)> = call.words().filter_map(setting).collect();
                self.sets(&set);
                if self.has_read_live && call.words().any(|word| word == SUBSTITUTED) {
                    self.goes_live();
                }
                true
            }
            _ => false,
        }
    }

    fn keeps_a_script(&mut self, call: Call<'_>, step: &Step) {
        let said = match call.program {
            "cat" | "tee" => step.given.join("\n"),
            "echo" | "printf" => call.rest().join(" "),
            _ => return,
        };
        let told = call.rest().into_iter().filter(|_| call.program == "tee");
        let into = step.writes.iter().map(String::as_str).chain(told);
        for path in into.filter(|_| !said.is_empty()) {
            let script = self.scripts.entry(plain(path).to_owned()).or_default();
            script.push_str(&said);
            script.push('\n');
        }
    }

    fn known(&self, words: &[String]) -> Vec<String> {
        known(&self.settings, words)
    }

    fn judged(&self, call: Call<'_>, given: &[String]) -> Option<Guard> {
        if call.has(&["--help"]) {
            return None;
        }
        let standing = Standing {
            ground: &self.ground,
            own_branch: self.own_branch,
            is_on_it: self.is_on_its_branch,
        };
        let cannot_be_undone = on_github::act(call)
            .or_else(|| docker::act(call))
            .or_else(|| push::act(call, &standing));
        let elsewhere = || {
            on_server::act(call, given)
                .or_else(|| rollout::act(call))
                .or_else(|| migration::act(call, &self.settings))
                .or_else(|| docker::on_another_machine(call, &self.settings))
        };
        cannot_be_undone
            .map(Guard::of(Kind::Final))
            .or_else(|| elsewhere().map(Guard::of(Kind::Server)))
    }
}

fn known(settings: &Settings, words: &[String]) -> Vec<String> {
    let mut known = Vec::with_capacity(words.len());
    for word in words {
        let name = word.strip_prefix('$').map(|name| {
            let braced = name.strip_prefix('{');
            braced
                .and_then(|name| name.strip_suffix('}'))
                .unwrap_or(name)
        });
        match name.and_then(|name| settings.get(name)) {
            Some(value) => known.extend(value.split_whitespace().map(str::to_owned)),
            None => known.push(word.clone()),
        }
    }
    known
}

fn plain(path: &str) -> &str {
    path.strip_prefix("./").unwrap_or(path)
}

fn is_a_live_file(word: &str) -> bool {
    let name = last_part(word);
    (name.starts_with(".env") || name.ends_with(".env")) && is_live(name)
}

fn roughly(command: &str) -> (Vec<Step>, Vec<Link>) {
    let parts = command.split(ENDS_A_PART).map(|part| {
        let words = part.split_whitespace();
        let words = words.map(|word| word.trim_matches(['"', '\'']).to_owned());
        words.collect::<Vec<String>>()
    });
    let said = parts.filter(|words| !words.is_empty());
    let steps: Vec<Step> = said.map(|words| Step::of(&words)).collect();
    let after_another = |at: usize| Link {
        fed_by: at.saturating_sub(1)..at,
        ..Link::default()
    };
    let links = (0..steps.len()).map(after_another).collect();
    (steps, links)
}
