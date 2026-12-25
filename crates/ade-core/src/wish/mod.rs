mod act;
mod call;
mod files;
mod git;
mod servers;
mod step;
mod tools;
mod words;

use std::path::Path;

use serde::{Deserialize, Serialize};

pub use act::{Act, Consequence, Weight};

use call::{Call, Ground};
use step::{Reading, known_place};

use crate::asked::revealed;
use crate::shell::{self, Step};
use crate::toil::Toil;

const MOST_ACTS: usize = 8;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wish {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    acts: Vec<Act>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    and_others: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    as_admin: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    is_vague: bool,
}

impl From<Act> for Wish {
    fn from(act: Act) -> Self {
        Self {
            acts: vec![act],
            ..Self::default()
        }
    }
}

pub fn of(command: &str) -> Wish {
    read(command, None)
}

pub fn inside(command: &str, folder: &Path) -> Wish {
    read(command, Some(folder))
}

fn goes_somewhere(step: &Step) -> Option<Option<&str>> {
    let mut words = step.words.iter().map(String::as_str);
    let program =
        words.find(|word| !matches!(*word, "do" | "then" | "else") && !word.contains('='))?;
    matches!(program, "cd" | "pushd")
        .then(|| words.find(|word| *word == "-" || !word.starts_with('-')))
}

fn feeds_a_script(step: &Step, earlier: &[&Step]) -> Option<Reading> {
    let words = step.words.iter().position(|word| word != "sudo")?;
    let call = Call {
        program: known_place(&step.words[words]),
        all: &step.words[words + 1..],
    };
    if !step.is_fed || !tools::is_fed_a_script(call) {
        return None;
    }
    let downloads = earlier.iter().any(|step| {
        let mut words = step.words.iter();
        words.any(|word| matches!(known_place(word), "curl" | "wget"))
    });
    Some(Reading {
        acts: downloads
            .then_some(Act::RunFromInternet)
            .into_iter()
            .collect(),
        is_unknown: !downloads,
        as_admin: words > 0,
        ..Reading::default()
    })
}

fn read(command: &str, folder: Option<&Path>) -> Wish {
    let Some(script) = shell::with_groups(command) else {
        return Wish::default();
    };
    let steps: Vec<&Step> = script.iter().flat_map(|part| &part.steps).collect();
    let mut ground = Ground {
        folder,
        is_left: false,
    };
    let mut wish = Wish::default();
    let mut is_unknown = revealed(command) != command;
    let mut is_steered = false;
    for (at, step) in steps.iter().enumerate() {
        if let Some(to) = goes_somewhere(step) {
            ground.goes_to(to);
        }
        let reading =
            feeds_a_script(step, &steps[..at]).unwrap_or_else(|| step::read(step, ground));
        is_steered |= reading.steers;
        is_unknown |= reading.is_unknown;
        wish.as_admin |= reading.as_admin;
        wish.is_vague |= reading.is_vague;
        for act in reading.acts {
            let is_sure = !is_steered || act.weight() == Weight::Final;
            is_unknown |= !is_sure;
            if is_sure && !wish.acts.contains(&act) {
                wish.acts.push(act);
            }
        }
    }
    wish.settled(is_unknown || is_steered)
}

impl Wish {
    fn settled(mut self, is_unknown: bool) -> Self {
        if self.acts.contains(&Act::RunFromInternet) {
            self.acts.retain(|act| *act != Act::Download);
        }
        if self.acts.iter().any(|act| !act.only_looks()) {
            self.acts.retain(|act| !act.only_looks());
        } else if is_unknown {
            self.acts.clear();
        }
        self.acts.sort_by_key(|act| std::cmp::Reverse(act.weight()));
        self.acts.truncate(MOST_ACTS);
        self.and_others = is_unknown && !self.acts.is_empty();
        self
    }

    pub fn acts(&self) -> &[Act] {
        &self.acts
    }

    pub fn is_known(&self) -> bool {
        !self.acts.is_empty()
    }

    pub fn weight(&self) -> Weight {
        let acts = self.acts.iter().map(Act::weight);
        let admin = self.as_admin.then_some(Weight::Final);
        acts.chain(admin).max().unwrap_or_default()
    }

    pub fn consequences(&self) -> Vec<Consequence> {
        let own = self.acts.iter().filter_map(Act::consequence);
        let vague = self.is_vague.then_some(Consequence::SomewhereUnsaid);
        let admin = self.as_admin.then_some(Consequence::AsAdministrator);
        let mut all: Vec<Consequence> = Vec::new();
        for consequence in own.chain(vague).chain(admin) {
            if !all.contains(&consequence) {
                all.push(consequence);
            }
        }
        all
    }

    pub fn toil(&self) -> Toil {
        let mut toils = self.acts.iter().map(Act::toil);
        let first = toils.next().unwrap_or_default();
        match toils.any(|toil| toil == Toil::Checks) {
            true => Toil::Checks,
            false => first,
        }
    }
}
