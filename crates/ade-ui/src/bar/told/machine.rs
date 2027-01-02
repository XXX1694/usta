use std::ops::Range;

use ade_words as say;

use crate::bar::cell::{Cell, Run, Sign, Turn, What};
use crate::bar::facts::{Agents, Limit, Limits};
use crate::release::Offered;

const MOST_NAMES: usize = 5;
const NEARLY_SPENT: Range<u8> = NEARLY..100;
const NEARLY: u8 = Limits::NEARLY;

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
    let sessions = (working > 0).then(|| Run::quiet(say::bar::sessions_work(working)));
    let waits = (waiting > 0).then(|| {
        let waits = Run::bright(say::window::need_you(waiting));
        match agents.waits_out_of_sight {
            true => waits.signed(Sign::Waits),
            false => waits,
        }
    });
    let both: Vec<Run> = works.into_iter().chain(waits.clone()).collect();
    let at_length: Vec<Run> = sessions.into_iter().chain(waits.clone()).collect();
    let told: Vec<&str> = at_length.iter().map(|run| run.text.as_str()).collect();
    let spoken = told.join(", ");
    let cell = (!both.is_empty()).then(|| Cell::new(What::Agents, both, spoken))?;
    let cell = match working > 0 {
        true => cell.at_length(at_length),
        false => cell,
    };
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
        Of::Week => say::bar::week(limit.percent),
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
    let is_nearly_spent = fullest.percent >= NEARLY;
    let resets = fullest.resets.as_ref().filter(|_| is_nearly_spent);
    let used = match (resets, both.as_slice()) {
        _ if is_told_by_the_queue && is_nearly_spent => alone(of, fullest),
        (Some(at), _) => say::bar::limit_until(alone(of, fullest), at),
        (None, [(_, hours), (_, week)]) => {
            say::bar::both_limits(alone(Of::FiveHours, hours), alone(Of::Week, week))
        }
        (None, _) => alone(of, fullest),
    };
    let told: Vec<String> = both.iter().map(|(of, limit)| whole(*of, limit)).collect();
    let said = |text: String| match NEARLY_SPENT.contains(&fullest.percent) {
        true => vec![Run::bright(text)],
        false => vec![Run::quiet(text)],
    };
    let (whole, short) = match limits.is_beside_a_guest {
        true => (
            say::bar::limit_of_claude(used),
            say::bar::limit_share_of_claude(fullest.percent),
        ),
        false => (
            say::bar::limit(used),
            say::bar::limit_share(fullest.percent),
        ),
    };
    let short = said(short);
    let cell = Cell::new(What::Plan, said(whole), told.join(", "));
    let cell = cell.shorter(Turn::LongWords, short);
    let meaning = say::bar::how_much_of_the_plan().to_owned();
    Some(cell.tells(told.into_iter().chain([meaning])))
}

pub(super) fn version(here: &str, offered: Option<&Offered>) -> Cell {
    let Some(offered) = offered else {
        let name = say::update::usta(here);
        return Cell::new(What::Version, vec![Run::quiet(here)], &*name).tells([name.clone()]);
    };
    let said = |text: &str| vec![Run::bright(text).signed(Sign::Feather)];
    let whole = match &offered.lead {
        Some(lead) => {
            let lead = Run::quiet(lead).signed(Sign::Feather);
            vec![lead, Run::bright(&offered.text)]
        }
        None => said(&offered.text),
    };
    let cell = Cell::new(What::Version, whole, &*offered.spoken);
    let cell = match &offered.shorter {
        Some(shorter) => cell.shorter(Turn::LongWords, said(shorter)),
        None => cell,
    };
    let told = [offered.spoken.clone()]
        .into_iter()
        .chain(offered.why.clone());
    cell.tells(told)
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, said_in};

    use super::*;

    #[test]
    fn beside_another_agent_the_limit_says_whose_it_is() {
        let used = Limits {
            five_hours: Some(Limit {
                percent: 41,
                resets: None,
            }),
            week: None,
            is_beside_a_guest: true,
        };
        let told = [Tongue::English, Tongue::Russian].map(|tongue| {
            let cell = said_in(tongue, || limits(&used, false)).unwrap();
            let short = cell.shorter.unwrap().1[0].text.clone();
            [cell.runs[0].text.clone(), short]
        });
        assert_eq!(
            told,
            [
                ["Claude limit: 5h 41%", "Claude limit 41%"],
                ["Лимит Claude: 5\u{a0}ч 41%", "Лимит Claude 41%"]
            ]
        );
    }
}
