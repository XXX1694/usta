use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_core::Lack;

use crate::blueprint::{Blueprint, Plan};
use crate::docker::{Docker, first_complaint, told_to_stay_near};
use crate::holder::{Holder, Lsof};
use crate::place::Place;
use crate::seen::{Seen, Service};

const PATIENCE: Duration = Duration::from_secs(30);
const TAKEN: [&str; 2] = ["port is already allocated", "address already in use"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    Start(String),
    StartAll,
    Stop(Service),
    StopAll,
    Restart(Service),
    Shell(Service),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Taken {
    By(Holder),
    BySomebody,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ready {
    Goes(Order),
    PortIsTaken {
        service: String,
        port: u16,
        taken: Taken,
    },
    Differs(Blueprint),
    NameIsTaken {
        project: String,
        folder: Option<PathBuf>,
    },
    IsGone,
    Unread(String),
    NotUnderstood,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub line: String,
    pub folder: PathBuf,
    pub restarts: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unread {
    Said(String),
    InAnotherForm,
}

impl From<Unread> for Ready {
    fn from(unread: Unread) -> Self {
        match unread {
            Unread::Said(why) => Ready::Unread(why),
            Unread::InAnotherForm => Ready::NotUnderstood,
        }
    }
}

impl Docker {
    pub fn blueprint(&self, root: &Path) -> Result<Result<Blueprint, Unread>, Lack> {
        let here = self.program().clone().in_folder(root);
        let every = ["compose", "--profile", "*", "config"];
        let whole = [&every[..], &["--format", "json"]].concat();
        let unresolved = [&whole[..], &["--no-env-resolution"]].concat();
        let prints = [&every[..], &["--hash", "*"]].concat();
        let whole = match here.asked(&whole, PATIENCE) {
            Ok(answer) => answer.printed,
            Err(Lack::Said(why)) => return Ok(Err(Unread::Said(first_complaint(&why)))),
            Err(lack) => return Err(lack),
        };
        let prints = match here.asked(&prints, PATIENCE) {
            Ok(answer) => answer.text(),
            Err(Lack::Said(why)) => return Ok(Err(Unread::Said(first_complaint(&why)))),
            Err(lack) => return Err(lack),
        };
        let unresolved = here.asked(&unresolved, PATIENCE).ok();
        let unresolved = unresolved.as_ref().map(|answer| answer.printed.as_slice());
        let read = Blueprint::read(root, &whole, unresolved, &prints);
        Ok(read.ok_or(Unread::InAnotherForm))
    }

    pub fn prepare(
        &self,
        act: &Act,
        place: &Place,
        is_allowed: impl FnOnce(&Blueprint) -> bool,
        lsof: Option<&Lsof>,
    ) -> Result<Ready, Lack> {
        let place = place.as_the_disk_names_it();
        let seen = self.look(&place)?;
        let wanted = match act {
            Act::Start(name) => Some(name.as_str()),
            Act::StartAll => None,
            Act::Stop(service) | Act::Restart(service) | Act::Shell(service) => {
                let is_there = seen
                    .services
                    .iter()
                    .any(|known| is_the_same(known, service));
                return Ok(match is_there {
                    true => Ready::Goes(self.order(act, &place, false)),
                    false => Ready::IsGone,
                });
            }
            Act::StopAll => None,
        };
        let blueprint = match self.blueprint(place.root())? {
            Ok(blueprint) => blueprint,
            Err(unread) => return Ok(unread.into()),
        };
        if let Some(folder) = seen.who_else_is_named(&blueprint.project) {
            return Ok(Ready::NameIsTaken {
                project: blueprint.project,
                folder,
            });
        }
        if *act == Act::StopAll {
            return Ok(Ready::Goes(self.order(act, &place, false)));
        }
        if wanted.is_some_and(|name| blueprint.plan(name).is_none()) {
            return Ok(Ready::IsGone);
        }
        if !is_allowed(&blueprint) {
            return Ok(Ready::Differs(blueprint));
        }
        if let Some(taken) = first_taken(&blueprint, wanted, &seen, lsof) {
            return Ok(taken);
        }
        let is_as_it_was = wanted.is_some_and(|name| {
            let print = blueprint.plan(name).map(|plan| plan.print.as_str());
            let made = seen.services.iter().filter(|known| known.is_made);
            let mut own = made.filter(|known| known.copy.is_none() && known.name == name);
            own.any(|known| known.print.as_deref() == print)
        });
        let mut order = self.order(act, &place, is_as_it_was);
        if !is_as_it_was {
            order.restarts = made_anew(&blueprint, wanted, &seen);
        }
        Ok(Ready::Goes(order))
    }

    fn order(&self, act: &Act, place: &Place, is_as_it_was: bool) -> Order {
        let of = |service: &Service, verb: &str| {
            let mut words = vec!["compose".to_owned()];
            if let Some(project) = &service.project {
                words.extend(["-p".to_owned(), project.clone()]);
            }
            words.extend([verb.to_owned(), "--".to_owned(), service.name.clone()]);
            words
        };
        let plain = |words: &[&str]| words.iter().map(|word| (*word).to_owned()).collect();
        let words: Vec<String> = match act {
            Act::Start(name) if is_as_it_was => plain(&["compose", "start", "--", name]),
            Act::Start(name) => plain(&["compose", "up", "-d", "--", name]),
            Act::StartAll => plain(&["compose", "up", "-d"]),
            Act::StopAll => plain(&["compose", "stop"]),
            Act::Stop(service) => of(service, "stop"),
            Act::Restart(service) => of(service, "restart"),
            Act::Shell(service) => {
                let mut words = of(service, "exec");
                words.push("sh".to_owned());
                words
            }
        };
        let program = self.program().path().to_string_lossy().into_owned();
        let line = told_to_stay_near().chain([program]).chain(words);
        let line: Vec<String> = line.map(|word| quoted(&word)).collect();
        Order {
            line: line.join(" "),
            folder: place.root().to_owned(),
            restarts: Vec::new(),
        }
    }
}

fn is_the_same(known: &Service, wanted: &Service) -> bool {
    known.is_made && (&known.name, &known.project) == (&wanted.name, &wanted.project)
}

fn made_anew(blueprint: &Blueprint, wanted: Option<&str>, seen: &Seen) -> Vec<String> {
    let has_changed = |plan: &&Plan| {
        let mut services = seen.services.iter();
        services.any(|known| {
            let is_ours = known.is_made && known.copy.is_none() && known.name == plan.name;
            is_ours
                && known.condition.is_up()
                && known.print.as_deref() != Some(plan.print.as_str())
        })
    };
    let plans = blueprint.all_that_start_with(wanted).into_iter();
    plans
        .filter(has_changed)
        .map(|plan| plan.name.clone())
        .collect()
}

fn first_taken(
    blueprint: &Blueprint,
    wanted: Option<&str>,
    seen: &Seen,
    lsof: Option<&Lsof>,
) -> Option<Ready> {
    let is_up = |name: &str| {
        let mut services = seen.services.iter();
        services.any(|known| known.name == name && known.copy.is_none() && known.condition.is_up())
    };
    let plans = blueprint.all_that_start_with(wanted);
    let sleeping = plans.into_iter().filter(|plan| !is_up(&plan.name));
    let mut ports = sleeping.flat_map(|plan| plan.ports.iter().map(move |port| (plan, port)));
    ports.find_map(|(plan, port)| {
        let of_docker = seen.holder(port.published, &plan.name);
        let holder = of_docker.or_else(|| lsof?.holder(port.published))?;
        Some(Ready::PortIsTaken {
            service: plan.name.clone(),
            port: port.published,
            taken: Taken::By(holder),
        })
    })
}

pub fn port_that_was_taken(said: &str) -> Option<u16> {
    let line = said
        .lines()
        .find(|line| TAKEN.iter().any(|sign| line.contains(sign)))?;
    let numbers = line.match_indices(':').filter_map(|(at, _)| {
        let digits = line[at + 1..].split(|letter: char| !letter.is_ascii_digit());
        digits.into_iter().next()?.parse::<u16>().ok()
    });
    numbers.into_iter().find(|port| *port > 0)
}

pub fn reason_in(said: &str) -> Option<String> {
    let lines: Vec<&str> = said.lines().map(str::trim).collect();
    let mut lines = lines.into_iter().rev().filter(|line| !line.is_empty());
    let last = lines.next()?;
    let error = lines.find(|line| line.to_ascii_lowercase().contains("error"));
    let is_told = last.to_ascii_lowercase().contains("error");
    Some(error.filter(|_| !is_told).unwrap_or(last).to_owned())
}

fn quoted(word: &str) -> String {
    let is_plain = |letter: char| letter.is_ascii_alphanumeric() || "/._-=".contains(letter);
    match !word.is_empty() && word.chars().all(is_plain) {
        true => word.to_owned(),
        false => format!("'{}'", word.replace('\'', r"'\''")),
    }
}
