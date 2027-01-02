mod line;

use ade_core::forge::Kind;
use ade_words as say;

use super::next::{Foot, Next};
use crate::cockpit::GitView;
use crate::forge::PrSign;

pub(super) use self::line::{height, line};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stop {
    Commit,
    Push,
    Pr,
    Merged,
}

impl Stop {
    pub(super) fn name(self, kind: Kind, is_over: bool) -> &'static str {
        match (self, kind) {
            (Stop::Commit, _) => say::road::commit(),
            (Stop::Push, _) => say::road::push(),
            (Stop::Pr, Kind::GitHub) => say::road::pr(),
            (Stop::Pr, Kind::GitLab) => say::road::mr(),
            (Stop::Merged, _) if is_over => say::road::merged(),
            (Stop::Merged, _) => say::road::merge(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Road {
    pub(super) stops: Vec<Stop>,
    pub(super) at: usize,
    pub(super) has_a_pr: bool,
    pub(super) needs_you: bool,
    pub(super) kind: Kind,
}

fn stops(view: &GitView, foot: &Foot) -> Vec<Stop> {
    let has_a_server = view.remote || view.server.is_some();
    let on_base = view.base.is_none() || view.on_base();
    let merges_here = foot.next == Some(Next::Merge);
    match (has_a_server, on_base) {
        _ if foot.pr.is_some() || foot.over.is_some() => ALL.to_vec(),
        (true, false) => ALL.to_vec(),
        (true, true) => vec![Stop::Commit, Stop::Push],
        (false, _) if merges_here => vec![Stop::Commit, Stop::Merged],
        (false, _) => vec![Stop::Commit],
    }
}

const ALL: [Stop; 4] = [Stop::Commit, Stop::Push, Stop::Pr, Stop::Merged];

impl Road {
    pub(super) fn of(view: &GitView, foot: &Foot) -> Option<Self> {
        let is_usual = view.under_way.is_none()
            && view.snapshot.branch.is_some()
            && !view.snapshot.has_conflicts();
        if !is_usual {
            return None;
        }
        let stops = stops(view, foot);
        let pr = foot.pr.as_ref();
        let is_merged = pr.is_some_and(|pr| pr.is_merged());
        let is_closed = pr.is_some_and(|pr| pr.is_over && !pr.is_merged());
        let needs_you = pr.is_some_and(|pr| pr.sign == Some(PrSign::NeedsYou) && !pr.is_dim());
        let stop = match foot.next {
            _ if !view.files.is_empty() => Some(Stop::Commit),
            _ if is_merged => None,
            _ if pr.is_some() => Some(Stop::Pr),
            Some(Next::Get | Next::Push) => Some(Stop::Push),
            Some(Next::OpenPr | Next::Enter(_)) => Some(Stop::Pr),
            Some(Next::Merge) => Some(Stop::Merged),
            _ if view.made.is_empty() => return None,
            _ if !view.remote => stops.get(1).copied(),
            _ => None,
        };
        let place = |stop: Stop| stops.iter().position(|known| *known == stop);
        let at = stop.and_then(place).unwrap_or(stops.len());
        Some(Self {
            at,
            has_a_pr: !is_closed && (pr.is_some() || foot.over.is_some()),
            needs_you,
            kind: view.repo.as_ref().map_or(Kind::GitHub, |repo| repo.kind),
            stops,
        })
    }

    pub(super) fn before_its_end(mut self) -> Self {
        self.at = self.at.min(self.stops.len().saturating_sub(1));
        self
    }

    pub(super) fn is_a_line(&self) -> bool {
        self.stops.len() > 1
    }

    pub(super) fn is_over(&self) -> bool {
        self.at >= self.stops.len()
    }

    pub(super) fn stop(&self) -> Option<Stop> {
        self.stops.get(self.at).copied()
    }

    fn has_passed(&self, place: usize) -> bool {
        let is_open_pr = self.has_a_pr && self.stops[place] == Stop::Pr;
        place < self.at || (is_open_pr && place != self.at)
    }

    fn spoken(&self) -> String {
        let last = self.stops.len().saturating_sub(1);
        let place = self.at.min(last);
        let name = self.stops.get(place);
        let name = name.map(|stop| stop.name(self.kind, self.is_over()));
        let name = name.unwrap_or_default();
        match self.is_over() {
            true => name.to_owned(),
            false => say::road::stands(place + 1, self.stops.len(), name),
        }
    }
}

#[cfg(test)]
mod tests;
