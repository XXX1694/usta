mod around;
mod machine;
mod session;

pub(super) use self::around::told_of;
use super::cell::{Cell, Row, Run, Sign, What};
use super::facts::{Facts, Goes, Queue};
use ade_words as say;

fn settings(is_open: bool) -> Cell {
    let name = say::settings::settings();
    let gear = Run {
        is_bright: is_open,
        ..Run::quiet("").signed(Sign::Gear)
    };
    Cell::new(What::Settings, vec![gear], name).tells([name.to_owned()])
}

fn told_elsewhere_than_at_home(facts: &Facts) -> Option<&Queue> {
    facts.queue.as_ref().filter(|_| !facts.is_at_home)
}

fn only_what_is_in_the_way(facts: &Facts) -> Row {
    let of_the_app = facts.in_the_way.iter();
    let of_the_app = of_the_app.filter(|_| facts.has_a_fault_of_the_app());
    let right = [
        told_elsewhere_than_at_home(facts).map(around::queue),
        around::missed(facts.missed),
    ];
    Row {
        left: of_the_app.map(around::in_the_way).collect(),
        right: right.into_iter().flatten().collect(),
    }
}

pub fn row(facts: &Facts, is_whole: bool) -> Row {
    if !is_whole {
        return only_what_is_in_the_way(facts);
    }
    let agents = match facts.is_at_home {
        true => None,
        false => machine::agents(&facts.agents),
    };
    let chat = facts.chat.iter().flat_map(session::cells);
    let left = [settings(facts.is_in_settings)]
        .into_iter()
        .chain(facts.in_the_way.as_ref().map(around::in_the_way))
        .chain(chat);
    let reading = facts.reading.as_ref();
    let port = facts.chat.as_ref().and_then(|chat| chat.port.as_ref());
    let queue = told_elsewhere_than_at_home(facts);
    let is_told_by_the_queue = queue.is_some_and(|queue| matches!(queue.goes, Goes::Until(_)));
    let right = [
        reading.and_then(around::server),
        reading.and_then(around::place),
        facts.services.as_ref().map(around::services),
        port.map(around::port),
        queue.map(around::queue),
        around::missed(facts.missed),
        agents,
        machine::limits(&facts.limits, is_told_by_the_queue),
        Some(machine::version(&facts.version, facts.offered.as_ref())),
    ];
    Row {
        left: left.collect(),
        right: right.into_iter().flatten().collect(),
    }
}

#[cfg(test)]
mod tests;
