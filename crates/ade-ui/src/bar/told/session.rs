use ade_core::DiffStat;
use ade_words as say;

use crate::bar::cell::{Cell, Run, Sign, What};
use crate::bar::facts::{Branch, Chat, Server};

const AHEAD: char = '↑';
const BEHIND: char = '↓';
const MINUS: char = '−';

fn arrows(branch: &Branch) -> Option<String> {
    let of = |arrow: char, count: u32| (count > 0).then(|| format!("{arrow}{count}"));
    let both = [of(AHEAD, branch.ahead), of(BEHIND, branch.behind)];
    let both: Vec<String> = both.into_iter().flatten().collect();
    (!both.is_empty()).then(|| both.join(" "))
}

fn stands(branch: &Branch) -> Option<String> {
    let count = |many: u32| usize::try_from(many).unwrap_or(usize::MAX);
    let ahead = (branch.ahead > 0).then(|| say::bar::ahead(count(branch.ahead)));
    let behind = (branch.behind > 0).then(|| say::bar::behind(count(branch.behind)));
    match branch.stands {
        Server::Nowhere => None,
        Server::WithoutIt => Some(say::bar::only_here().to_owned()),
        Server::HasIt if ahead.is_none() && behind.is_none() => {
            Some(say::bar::all_sent().to_owned())
        }
        Server::HasIt => {
            let both: Vec<String> = ahead.into_iter().chain(behind).collect();
            Some(both.join(", "))
        }
    }
}

fn branch(branch: &Branch) -> Cell {
    let name = Run {
        gives_way: true,
        ..Run::quiet(&branch.name).signed(Sign::Branch)
    };
    let stands = stands(branch);
    let spoken = match &stands {
        Some(stands) => say::bar::branch(&branch.name, stands),
        None => say::bar::branch_alone(&branch.name),
    };
    let runs = [name].into_iter().chain(arrows(branch).map(Run::quiet));
    Cell::new(What::Branch, runs.collect(), spoken)
        .tells([branch.name.clone()].into_iter().chain(stands))
}

fn changes(stat: DiffStat) -> Cell {
    let files = say::count::files(usize::try_from(stat.files).unwrap_or(usize::MAX));
    let lines = [('+', stat.added), (MINUS, stat.removed)];
    let lines = lines.into_iter().filter(|(_, count)| *count > 0);
    let shown = lines.fold(files.clone(), |shown, (sign, count)| {
        format!("{shown} {sign}{count}")
    });
    let spoken = say::bar::changes(&files, stat.added, stat.removed);
    Cell::new(What::Changes, vec![Run::quiet(shown)], spoken)
        .tells([say::bar::not_committed(files)])
}

pub(super) fn cells(chat: &Chat) -> impl Iterator<Item = Cell> {
    let branch = chat.branch.as_ref().map(branch);
    branch.into_iter().chain(chat.changes.map(changes))
}
