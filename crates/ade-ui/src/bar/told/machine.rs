use std::ops::Range;

use ade_words as say;

use crate::bar::cell::{Cell, Run, Sign, Turn, What};
use crate::bar::facts::{Agents, Limit, Limits};
use crate::release::Offered;

const MOST_NAMES: usize = 5;
const NEARLY_SPENT: Range<u8> = 80..100;
const NEARLY: u8 = NEARLY_SPENT.start;

fn names(agents: &Agents) -> Vec<String> {
    let waiting = agents.waiting.iter().map(say::bar::one_waits);
    let working = agents.working.iter().map(say::bar::one_works);
    let mut names: Vec<String> = waiting.chain(working).collect();
    let over = names.len().saturating_sub(MOST_NAMES);
    names.truncate(MOST_NAMES);
    names.extend((over > 0).then(|| say::bar::and_more(over)));
    names
}

pub(super) fn agents(agents: &Agents) -> Option<Cell> {
    let (working, waiting) = (agents.working.len(), agents.waiting.len());
    let works = (working > 0).then(|| Run::quiet(say::bar::working(working)));
    let waits = (waiting > 0).then(|| {
        let waits = Run::bright(say::window::need_you(waiting));
        match agents.waits_out_of_sight {
            true => waits.signed(Sign::Waits),
            false => waits,
        }
    });
    let both: Vec<Run> = works.into_iter().chain(waits.clone()).collect();
    let told: Vec<&str> = both.iter().map(|run| run.text.as_str()).collect();
    let spoken = told.join(", ");
    let cell = (!both.is_empty()).then(|| Cell::new(What::Agents, both, spoken))?;
    let cell = match waits.filter(|_| working > 0) {
        Some(waits) => cell.shorter(Turn::WhoWorks, vec![waits]),
        None => cell,
    };
    Some(cell.tells(names(agents)))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Of {
    FiveHours,
    Week,
}

fn alone(of: Of, limit: &Limit) -> String {
    match of {
        Of::FiveHours => say::bar::five_hours(limit.percent),
        Of::Week => say::bar::week_alone(limit.percent),
    }
}

fn whole(of: Of, limit: &Limit) -> String {
    let percent = limit.percent;
    match (of, &limit.resets) {
        (Of::FiveHours, None) => say::sidebar::five_hours_used(percent),
        (Of::FiveHours, Some(at)) => say::sidebar::five_hours_used_until(percent, at),
        (Of::Week, None) => say::sidebar::week_used(percent),
        (Of::Week, Some(at)) => say::sidebar::week_used_until(percent, at),
    }
}

pub(super) fn limits(limits: &Limits, is_told_by_the_queue: bool) -> Option<Cell> {
    let both = [
        (Of::FiveHours, limits.five_hours.as_ref()),
        (Of::Week, limits.week.as_ref()),
    ];
    let both = both
        .into_iter()
        .filter_map(|(of, limit)| Some((of, limit?)));
    let both: Vec<(Of, &Limit)> = both.collect();
    let (of, fullest) = *both.iter().rev().max_by_key(|(_, limit)| limit.percent)?;
    let short = alone(of, fullest);
    let resets = fullest.resets.as_ref().filter(|_| !is_told_by_the_queue);
    let long = match (resets, both.as_slice()) {
        (_, _) if is_told_by_the_queue && fullest.percent >= NEARLY => None,
        (Some(at), _) if fullest.percent >= NEARLY => Some(say::bar::limit_until(&short, at)),
        (_, [(_, hours), (_, week)]) => {
            let hours = say::bar::five_hours(hours.percent);
            Some(say::bar::both_limits(hours, say::bar::week(week.percent)))
        }
        _ => None,
    };
    let told: Vec<String> = both.iter().map(|(of, limit)| whole(*of, limit)).collect();
    let said = |text: String| match NEARLY_SPENT.contains(&fullest.percent) {
        true => vec![Run::bright(text)],
        false => vec![Run::quiet(text)],
    };
    let spoken = told.join(", ");
    let cell = match long {
        Some(long) => {
            Cell::new(What::Plan, said(long), spoken).shorter(Turn::LongWords, said(short))
        }
        None => Cell::new(What::Plan, said(short), spoken),
    };
    Some(cell.tells(told))
}

pub(super) fn version(here: &str, offered: Option<&Offered>) -> Cell {
    let Some(offered) = offered else {
        let name = say::update::usta(here);
        return Cell::new(What::Version, vec![Run::quiet(here)], &*name).tells([name.clone()]);
    };
    let said = |text: &str| vec![Run::bright(text).signed(Sign::Feather)];
    let cell = Cell::new(What::Version, said(&offered.text), &*offered.spoken);
    let cell = match &offered.shorter {
        Some(shorter) => cell.shorter(Turn::LongWords, said(shorter)),
        None => cell,
    };
    let told = [offered.spoken.clone()]
        .into_iter()
        .chain(offered.why.clone());
    cell.tells(told)
}
