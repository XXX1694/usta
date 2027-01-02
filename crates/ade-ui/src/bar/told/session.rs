use ade_core::DiffStat;
use ade_words as say;

use crate::bar::cell::{Cell, Run, Sign, Turn, What};
use crate::bar::facts::{Branch, Chat, Checked, Checks, Context, Fares, Pr, Server};

const AHEAD: char = '↑';
const BEHIND: char = '↓';
const MINUS: char = '−';
const FOLDER: char = '/';
const FILLS_UP: u8 = 70;

fn count(many: u32) -> usize {
    usize::try_from(many).unwrap_or(usize::MAX)
}

fn arrows(branch: &Branch) -> Option<String> {
    let of = |arrow: char, count: u32| (count > 0).then(|| format!("{arrow}{count}"));
    let both = [of(AHEAD, branch.ahead), of(BEHIND, branch.behind)];
    let both: Vec<String> = both.into_iter().flatten().collect();
    (!both.is_empty()).then(|| both.join(" "))
}

fn stands(branch: &Branch) -> Option<String> {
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

fn named(name: &str, branch: &Branch) -> Vec<Run> {
    let name = Run {
        gives_way: true,
        ..Run::quiet(name).signed(Sign::Branch)
    };
    let arrows = arrows(branch).map(Run::quiet);
    [name].into_iter().chain(arrows).collect()
}

fn branch(branch: &Branch) -> Cell {
    let stands = stands(branch);
    let spoken = match &stands {
        Some(stands) => say::bar::branch(&branch.name, stands),
        None => say::bar::branch_alone(&branch.name),
    };
    let tip = [branch.name.clone()].into_iter().chain(stands);
    let cell = Cell::new(What::Branch, named(&branch.name, branch), spoken).tells(tip);
    match branch.name.rsplit_once(FOLDER) {
        Some((_, own)) if !own.is_empty() => {
            cell.shorter(Turn::NameOfTheBranch, named(own, branch))
        }
        _ => cell,
    }
}

fn changes(stat: DiffStat) -> Cell {
    let files = say::count::files(count(stat.files));
    let lines = [('+', stat.added), (MINUS, stat.removed)];
    let lines = lines.into_iter().filter(|(_, count)| *count > 0);
    let shown = lines.fold(files.clone(), |shown, (sign, count)| {
        format!("{shown} {sign}{count}")
    });
    let spoken = say::bar::changes(&files, stat.added, stat.removed);
    let tip = say::bar::not_committed(files);
    Cell::new(What::Changes, vec![Run::quiet(shown)], spoken).tells([tip])
}

fn checks(checks: &Checks) -> Cell {
    let sentence = |other: &'static str| {
        let own = checks.sentence.clone();
        own.unwrap_or_else(|| other.to_owned())
    };
    let run = match checks.stand {
        Checked::Going => Run::quiet(say::bar::checking()),
        Checked::Passed => Run::quiet(sentence(say::window::checks_passed())),
        Checked::Unknown => Run::quiet(say::bar::not_checked()),
        Checked::Failed(many) => {
            let words = match many {
                0 | 1 => sentence(say::window::checks_did_not_pass()),
                many => say::bar::so_many_failed(many),
            };
            Run::bright(words).signed(Sign::Failed)
        }
    };
    let line = checks.line.clone().unwrap_or_else(|| run.text.clone());
    let cell = Cell::new(What::Checks, vec![run], &*line).tells([line.clone()]);
    match checks.stand {
        Checked::Failed(many @ 2..) => {
            let short = Run::bright(say::bar::failed_in_short(many)).signed(Sign::Failed);
            cell.shorter(Turn::FineChecks, vec![short])
        }
        Checked::Failed(_) => cell,
        _ => cell.goes(Turn::FineChecks),
    }
}

fn pr(pr: &Pr) -> Cell {
    let said = |text: &str| match pr.stands {
        Fares::Broken => Run::bright(text).signed(Sign::Failed),
        Fares::Asked | Fares::Ready => Run::bright(text),
        Fares::Calm => Run::quiet(text),
    };
    let cell = Cell::new(What::Pr, vec![said(&pr.line)], &*pr.line).tells([pr.tip.clone()]);
    match pr.stands {
        Fares::Calm => cell.goes(Turn::CalmPr),
        _ if pr.line == pr.name => cell,
        _ => cell.shorter(Turn::WordsOfThePr, vec![said(&pr.name)]),
    }
}

fn context(context: &Context) -> Cell {
    let text = say::session::context_share(context.percent);
    let spoken = format!("{text}, {}", context.tokens);
    let meaning = say::bar::how_much_the_chat_holds().to_owned();
    let tip = [meaning, context.tokens.clone()];
    match context.percent >= FILLS_UP {
        true => Cell::new(What::Context, vec![Run::bright(text)], spoken).tells(tip),
        false => Cell::new(What::Context, vec![Run::quiet(text)], spoken)
            .tells(tip)
            .goes(Turn::Context),
    }
}

fn is_told_by_the_pr(checks: &Checks, pr: Option<&Pr>) -> bool {
    let Some(pr) = pr.filter(|pr| pr.tells_checks) else {
        return false;
    };
    match checks.stand {
        Checked::Failed(_) => pr.stands == Fares::Broken,
        Checked::Going | Checked::Passed | Checked::Unknown => true,
    }
}

pub(super) fn cells(chat: &Chat) -> impl Iterator<Item = Cell> {
    let own = chat.checks.as_ref();
    let own = own.filter(|checks| !is_told_by_the_pr(checks, chat.pr.as_ref()));
    let all = [
        chat.branch.as_ref().map(branch),
        chat.changes.map(changes),
        own.map(checks),
        chat.pr.as_ref().map(pr),
        chat.context.as_ref().map(context),
    ];
    all.into_iter().flatten()
}
