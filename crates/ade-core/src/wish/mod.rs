mod abroad;
mod act;
pub(crate) mod call;
mod databases;
mod doubts;
mod fetched;
pub(crate) mod files;
mod git;
pub(crate) mod ground;
mod request;
mod servers;
mod step;
mod things;
mod tools;
mod words;

use std::path::Path;

use serde::{Deserialize, Serialize};

pub use abroad::Abroad;
pub use act::{Act, Consequence, Weight};
pub use fetched::{Fetched, fetched};
pub use ground::Place;
pub use request::Request;
pub use things::Count;

use call::Call;
use ground::Ground;
use step::{Reading, begins, known_place};
use things::Things;

use crate::asked::revealed;
use crate::guard::{Guard, Kind};
use crate::shell::{self, Step};
use crate::strangers::Strangers;
use crate::toil::Toil;

const MOST_ACTS: usize = 8;
const MOST_KINDS: usize = 64;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wish {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    acts: Vec<Act>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    counts: Vec<Count>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    and_others: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    as_admin: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    is_vague: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    is_outside: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    runs_by_itself: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    brings_scripts: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    is_unread: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    guard: Option<Kind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    strangers: Option<Box<Strangers>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    private: Option<Box<str>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    abroad: Option<Box<Abroad>>,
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
    read(command, Place::default())
}

pub fn inside(command: &str, folder: &Path) -> Wish {
    let folder = Some(folder);
    let place = Place {
        folder,
        ..Place::default()
    };
    read(command, place)
}

pub fn from(command: &str, place: Place<'_>) -> Wish {
    read(command, place)
}

pub fn only_looks(command: &str, place: Place<'_>) -> bool {
    let Some(gathered) = gathered(command, place) else {
        return false;
    };
    let Gathered {
        wish,
        found,
        is_unknown,
    } = gathered;
    let is_far = command.contains("://");
    let looks = |act: &Act| act.only_looks() || (*act == Act::ReadGithub && !is_far);
    !(is_unknown || wish.as_admin || wish.is_vague || wish.brings_scripts)
        && found.iter().all(|(act, _)| looks(act))
}

struct Gathered {
    wish: Wish,
    found: Vec<(Act, Things)>,
    is_unknown: bool,
}

fn goes_somewhere(step: &Step) -> Option<Option<&str>> {
    let begun = begins(&step.words, &mut Reading::default());
    let mut words = step.words[begun..].iter().map(String::as_str);
    let program = words.next()?;
    let is_a_place = |word: &&str| *word == "-" || !word.starts_with('-');
    matches!(program, "cd" | "pushd").then(|| words.find(is_a_place))
}

#[derive(Default)]
struct FromTheInternet {
    is_met: bool,
    files: Vec<String>,
}

impl FromTheInternet {
    fn call(step: &Step) -> Option<(Call<'_>, Reading)> {
        let mut reading = Reading::default();
        let begun = begins(&step.words, &mut reading);
        let program = known_place(step.words.get(begun)?);
        let all = &step.words[begun + 1..];
        Some((Call { program, all }, reading))
    }

    fn meets(&mut self, step: &Step) {
        let Some((call, _)) = Self::call(step) else {
            return;
        };
        if !matches!(call.program, "curl" | "wget") {
            return;
        }
        self.is_met = true;
        let saved = files::names_what_it_saves(call).into_iter();
        let into = step.into.iter().map(String::as_str);
        let named = saved.chain(into).map(last_part).take(MOST_ACTS);
        self.files.extend(named.map(str::to_owned));
    }

    fn feeds(&self, step: &Step) -> Option<Reading> {
        let (call, mut reading) = Self::call(step)?;
        if !step.is_fed || !tools::is_fed_a_script(call) {
            return None;
        }
        reading
            .acts
            .extend(self.is_met.then_some(Act::RunFromInternet));
        reading.is_unknown |= !self.is_met || step.is_open;
        Some(reading)
    }

    fn is_run_by(&self, act: &Act) -> bool {
        matches!(act, Act::ScriptFile(name) if self.files.contains(name))
    }
}

fn last_part(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn read(command: &str, place: Place<'_>) -> Wish {
    match gathered(command, place) {
        Some(all) => all.wish.settled(all.found, all.is_unknown),
        None => Wish::unread(),
    }
}

fn gathered(command: &str, place: Place<'_>) -> Option<Gathered> {
    let script = shell::with_groups(command)?;
    let mut ground = Ground::of(place);
    let mut internet = FromTheInternet::default();
    let mut wish = Wish::default();
    let mut is_unknown = revealed(command) != command;
    let mut is_steered = false;
    let mut found: Vec<(Act, Things)> = Vec::new();
    let (mut folder, mut loops) = (0, 0_usize);
    for step in script.iter().flat_map(|part| &part.steps) {
        if let Some(to) = goes_somewhere(step) {
            ground.goes_to(to);
            folder += 1;
        }
        match step.words.first().map(String::as_str) {
            Some("for") => loops += 1,
            Some("done") => loops = loops.saturating_sub(1),
            _ => {}
        }
        let fed = internet.feeds(step);
        let reading = fed.unwrap_or_else(|| step::read(step, &ground));
        internet.meets(step);
        is_steered |= reading.steers;
        is_unknown |= reading.is_unknown;
        wish.as_admin |= reading.as_admin;
        wish.is_vague |= reading.is_vague;
        wish.brings_scripts |= reading.brings_scripts;
        let things = reading.things.stand_in(folder);
        let things = if loops > 0 { things.repeats() } else { things };
        for act in reading.acts {
            let act = match internet.is_run_by(&act) {
                true => Act::RunFromInternet,
                false => act,
            };
            let has_room = found.len() < MOST_KINDS || act.weight() == Weight::Final;
            let is_sure = has_room && (!is_steered || act.weight() == Weight::Final);
            is_unknown |= !is_sure;
            if !is_sure {
                continue;
            }
            match found.iter_mut().find(|(known, _)| *known == act) {
                Some((_, known)) => known.joins(things.clone()),
                None => found.push((act, things.clone())),
            }
        }
    }
    Some(Gathered {
        wish,
        found,
        is_unknown: is_unknown || is_steered,
    })
}

impl Wish {
    fn unread() -> Self {
        Self {
            is_unread: true,
            ..Self::default()
        }
    }

    fn settled(mut self, mut found: Vec<(Act, Things)>, is_unknown: bool) -> Self {
        if found.iter().any(|(act, _)| *act == Act::RunFromInternet) {
            found.retain(|(act, _)| *act != Act::Download);
        }
        if found.iter().any(|(act, _)| !act.only_looks()) {
            found.retain(|(act, _)| !act.only_looks());
        } else if is_unknown {
            found.clear();
        }
        found.sort_by_key(|(act, _)| std::cmp::Reverse(act.weight()));
        found.truncate(MOST_ACTS);
        let counts = found.iter().map(|(_, things)| things.count());
        let counts: Vec<Count> = counts.collect();
        if counts.iter().any(|count| *count != Count::Unsaid) {
            self.counts = counts;
        }
        self.acts = found.into_iter().map(|(act, _)| act).collect();
        self.and_others = is_unknown && !self.acts.is_empty();
        self
    }

    #[must_use]
    pub fn guarded(mut self, guard: Guard) -> Self {
        let known = self.acts.iter().position(|act| *act == guard.act);
        let counted = known.filter(|at| *at < self.counts.len());
        let count = counted.map(|at| self.counts.remove(at)).unwrap_or_default();
        match known {
            Some(at) => drop(self.acts.remove(at)),
            None => {
                self.and_others |= self.acts.len() > 1;
                self.acts.clear();
                self.counts.clear();
            }
        }
        if count != Count::Unsaid || !self.counts.is_empty() {
            self.counts.insert(0, count);
        }
        self.acts.insert(0, guard.act);
        self.guard = Some(guard.kind);
        self
    }

    #[must_use]
    pub fn beside(mut self, strangers: Strangers) -> Self {
        self.guard = self.guard.or(Some(Kind::Foreign));
        self.strangers = Some(Box::new(strangers));
        self
    }

    #[must_use]
    pub fn taking(mut self, private: &str) -> Self {
        self.private = Some(private.into());
        self
    }

    pub fn private(&self) -> Option<&str> {
        self.private.as_deref()
    }

    pub fn abroad(&self) -> Option<&Abroad> {
        self.abroad.as_deref()
    }

    pub fn guard(&self) -> Option<Kind> {
        self.guard
    }

    pub fn strangers(&self) -> Option<&Strangers> {
        self.strangers.as_deref()
    }

    pub fn acts(&self) -> &[Act] {
        &self.acts
    }

    pub fn is_known(&self) -> bool {
        !self.acts.is_empty()
    }

    pub fn may_be_allowed_for_good(&self) -> bool {
        self.weight() < Weight::Final
    }

    pub fn may_be_allowed_beside_the_chat(&self) -> bool {
        !self.is_unread && self.private.is_none() && self.may_be_allowed_for_good()
    }

    pub fn weight(&self) -> Weight {
        let acts = self.acts.iter().map(Act::weight);
        let is_final = self.as_admin || self.guard.is_some();
        let admin = is_final.then_some(Weight::Final);
        let is_noticed = self.is_outside || self.runs_by_itself;
        let noticed = is_noticed.then_some(Weight::Noticeable);
        acts.chain(admin).chain(noticed).max().unwrap_or_default()
    }

    pub fn consequences(&self) -> Vec<Consequence> {
        let on_a_server = self.guard == Some(Kind::Server);
        let unsaid = match self.guard {
            Some(Kind::Server) => Some(Consequence::ChangesAServer),
            Some(Kind::Final) => Some(Consequence::Undone),
            _ => None,
        };
        let own = self.acts.iter().filter_map(Act::consequence);
        let own = own.map(|follows| match follows {
            Consequence::LeavesTheMac if on_a_server => Consequence::ChangesAServer,
            follows => follows,
        });
        let guarded = self.acts.first().map(Act::consequence);
        let own = own.chain(unsaid.filter(|_| guarded == Some(None)));
        let vague = self.is_vague.then_some(Consequence::SomewhereUnsaid);
        let admin = self.as_admin.then_some(Consequence::AsAdministrator);
        let mut all: Vec<Consequence> = Vec::new();
        let scripts = self.brings_scripts.then_some(Consequence::BringsScripts);
        let itself = self.runs_by_itself.then_some(Consequence::RunsByItself);
        for consequence in own.chain(vague).chain(admin).chain(itself).chain(scripts) {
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
