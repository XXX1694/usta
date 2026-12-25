mod machine;
mod session;

use super::cell::{Cell, Row, Run, Sign, What};
use super::facts::Facts;
use ade_words as say;

fn settings() -> Cell {
    let name = say::settings::settings();
    let gear = Run::quiet("").signed(Sign::Gear);
    Cell::new(What::Settings, vec![gear], name).tells([name.to_owned()])
}

pub fn row(facts: &Facts) -> Row {
    let agents = machine::agents(&facts.agents);
    let (here, there) = match facts.chat {
        Some(_) => (None, agents),
        None => (agents, None),
    };
    let chat = facts.chat.iter().flat_map(session::cells);
    let left = [settings()].into_iter().chain(here).chain(chat);
    let right = there
        .into_iter()
        .chain(machine::limits(&facts.limits))
        .chain([machine::version(&facts.version, facts.offered.as_ref())]);
    Row {
        left: left.collect(),
        right: right.collect(),
    }
}

#[cfg(test)]
mod tests;
