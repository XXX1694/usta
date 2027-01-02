use ade_git::Halfway;
use ade_words as say;

use crate::closed::Part;
use crate::cockpit::GitView;
use crate::forge::{PrLine, PrOther, PrStep, WayIn};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Next {
    Commit,
    Get,
    Push,
    OpenPr,
    Merge,
    SeeConflicts,
    FinishMerge,
    BeginBranch,
    Enter(WayIn),
    Pr(PrStep),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Other {
    Push,
    OpenPr,
    OpenThere,
    Merge,
    AddServer,
    Terminal,
    AskToResolve,
    GiveUpMerge,
    DiscardAll,
    Pr(PrOther),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Foot {
    pub(super) line: String,
    pub(super) next: Option<Next>,
    pub(super) others: Vec<Other>,
    pub(super) pr: Option<PrLine>,
    pub(super) over: Option<String>,
    pub(super) needs: Option<Needs>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Needs {
    pub(super) told: String,
    pub(super) command: Option<String>,
}

fn unfinished(what: Halfway) -> &'static str {
    match what {
        Halfway::Merge => say::next::a_merge(),
        Halfway::Rebase => say::next::a_rebase(),
        _ => say::next::half_done(),
    }
}

fn is_open_here(view: &GitView) -> bool {
    view.merging.is_some() && Part::Code.is_open()
}

fn known(all: impl IntoIterator<Item = Option<Other>>) -> Vec<Other> {
    all.into_iter().flatten().collect()
}

impl Foot {
    fn stands(line: impl Into<String>) -> Self {
        Self {
            line: line.into(),
            next: None,
            others: Vec::new(),
            pr: None,
            over: None,
            needs: None,
        }
    }

    pub(super) fn does(line: impl Into<String>, next: Next, others: Vec<Other>) -> Self {
        Self {
            next: Some(next),
            others,
            ..Self::stands(line)
        }
    }

    fn offers(line: impl Into<String>, others: Vec<Other>) -> Self {
        Self {
            others,
            ..Self::stands(line)
        }
    }

    pub(super) fn when_nothing_was_done(self, view: &GitView) -> Self {
        let on_base = view.base.is_none() || view.on_base();
        let is_unsent = on_base && !view.is_on_a_copy_of_its_own();
        if !is_unsent || self.next != Some(Next::Push) {
            return self;
        }
        let others = std::iter::once(Other::Push).chain(self.others);
        Self {
            next: None,
            others: others.collect(),
            ..self
        }
    }

    pub(super) fn takes_a_message(&self, view: &GitView) -> bool {
        !view.files.is_empty() && self.next != Some(Next::SeeConflicts)
    }

    pub(super) fn only_tells(&self) -> bool {
        self.next.is_none() && self.others.first() == Some(&Other::Push)
    }

    pub(super) fn with(self, pr: Option<PrLine>, view: &GitView) -> Self {
        let head = view.snapshot.head.as_deref();
        let Some(pr) = pr.filter(|pr| pr.is_about(head)) else {
            return self;
        };
        let is_settled = match self.next {
            None => view.under_way.is_none(),
            Some(Next::Push) => pr.is_over,
            Some(next) => matches!(next, Next::OpenPr | Next::Merge),
        };
        if !is_settled {
            return Self {
                over: Some(pr.line),
                ..self
            };
        }
        let here = self.others.into_iter().chain(match self.next {
            Some(Next::Merge) => Some(Other::Merge),
            _ => None,
        });
        let here =
            here.filter(|other| !matches!(other, Other::OpenPr | Other::OpenThere | Other::Push));
        let others = pr.others.iter().copied().map(Other::Pr).chain(here);
        Self {
            line: pr.line.clone(),
            next: pr.step.map(Next::Pr),
            others: others.collect(),
            pr: Some(pr),
            over: None,
            needs: None,
        }
    }

    pub(super) fn through(self, way: Option<WayIn>, view: &GitView) -> Self {
        let way = way.filter(|_| self.pr.is_none());
        let Some((way, repo)) = way.zip(view.repo.as_ref()) else {
            return self;
        };
        let others = self.others.into_iter().map(|other| match other {
            Other::OpenPr => Other::OpenThere,
            other => other,
        });
        if self.next != Some(Next::OpenPr) {
            return Self {
                others: others.collect(),
                ..self
            };
        }
        Self {
            next: Some(Next::Enter(way)),
            others: std::iter::once(Other::OpenThere).chain(others).collect(),
            needs: Some(Needs {
                told: way.told(repo),
                command: way.mend(repo).line().filter(|_| way == WayIn::Install),
            }),
            ..self
        }
    }

    pub(super) fn also(mut self, others: Vec<PrOther>, may_not_merge: bool) -> Self {
        if self.pr.is_none() {
            return self;
        }
        let these = others.into_iter().map(Other::Pr);
        self.others.splice(0..0, these);
        if may_not_merge && matches!(self.next, Some(Next::Pr(PrStep::Merge { .. }))) {
            self.next = None;
        }
        self
    }

    pub(super) fn without_what_stands_there(mut self, runs_again: bool) -> Self {
        let runs_again = runs_again || self.next == Some(Next::Pr(PrStep::RunAgain));
        self.others.retain(|other| match other {
            Other::Pr(PrOther::OpenPage) => false,
            Other::Pr(PrOther::RunAgain) => !runs_again,
            _ => true,
        });
        self
    }

    pub(super) fn on_the_sheet(self, gives: Option<PrStep>) -> Self {
        let sees = [PrStep::SeeWhatFailed, PrStep::SeeComments].map(Next::Pr);
        match (self.next, gives) {
            (Some(next), Some(gives)) if sees.contains(&next) => Self {
                next: Some(Next::Pr(gives)),
                ..self
            },
            _ => self,
        }
    }

    pub(super) fn of(view: &GitView, can_merge: bool, is_changing: bool) -> Self {
        let snapshot = &view.snapshot;
        let clashes = snapshot.files.iter().filter(|file| file.is_conflicted());
        let clashes = clashes.count();
        if clashes > 0 {
            let line = say::next::conflicts(clashes);
            let may_give_up = is_open_here(view) && !is_changing;
            let gives_up = may_give_up.then_some(Other::GiveUpMerge);
            let others = known([Some(Other::AskToResolve), gives_up]);
            return Self::does(line, Next::SeeConflicts, others);
        }
        if is_open_here(view) {
            let gives_up = (!is_changing).then_some(Other::GiveUpMerge);
            let others = known([gives_up, Some(Other::Terminal)]);
            return Self::does(say::next::a_merge(), Next::FinishMerge, others);
        }
        if let Some(what) = view.under_way {
            return Self::offers(unfinished(what), vec![Other::Terminal]);
        }
        let has_a_branch = snapshot.branch.is_some() && snapshot.head.is_some();
        let own_copy = view.is_on_a_copy_of_its_own();
        let on_base = view.base.is_none() || view.on_base();
        let commits = view.unmerged as usize;
        let carried = match !on_base && commits > 0 {
            true => commits.max(view.made.len()),
            false => commits,
        };
        let unsent = match (own_copy, on_base) {
            (true, _) => Some(snapshot.ahead as usize),
            (false, true) => None,
            (false, false) => Some(carried),
        };
        let can_push = view.remote && has_a_branch && unsent != Some(0);
        let can_open = view.remote && has_a_branch && !on_base && commits > 0;
        let merge = can_merge.then_some(Other::Merge);
        let server = (!view.remote && has_a_branch).then_some(Other::AddServer);
        if !view.files.is_empty() {
            let files = say::next::files(view.files.len());
            let line = match is_changing {
                true => say::next::still_changing(files),
                false => files,
            };
            let push = can_push.then_some(Other::Push);
            let open = can_open.then_some(Other::OpenPr);
            let discard = (!is_changing).then_some(Other::DiscardAll);
            return Self::does(
                line,
                Next::Commit,
                known([push, open, merge, server, discard]),
            );
        }
        if !has_a_branch {
            return match snapshot.head.is_some() {
                true => Self::does(say::next::no_branch(), Next::BeginBranch, Vec::new()),
                false => Self::stands(say::next::no_changes()),
            };
        }
        if own_copy && snapshot.behind > 0 {
            let line = say::next::newer_there(snapshot.behind as usize);
            let push = can_push.then_some(Other::Push);
            return Self::does(line, Next::Get, known([push, merge]));
        }
        if can_push {
            let open = can_open.then_some(Other::OpenPr);
            let line = unsent.map(say::next::to_push);
            let line = line.unwrap_or_else(|| say::next::not_sent().to_owned());
            return Self::does(line, Next::Push, known([open, merge]));
        }
        if can_open {
            let line = match view.server {
                Some(server) => say::next::all_there(carried, server),
                None => say::next::all_on_the_server(carried),
            };
            return Self::does(line, Next::OpenPr, known([merge]));
        }
        if can_merge {
            let line = say::next::only_here(commits);
            return Self::does(line, Next::Merge, known([server]));
        }
        if !on_base {
            return match commits {
                0 => Self::stands(say::next::no_changes()),
                many => Self::offers(say::next::only_here(many), known([server])),
            };
        }
        match view.remote {
            true => Self::stands(match view.server {
                Some(server) => say::next::everything_there(server),
                None => say::next::everything_on_the_server().to_owned(),
            }),
            false => Self::offers(say::next::everything_here(), known([server])),
        }
    }
}

#[cfg(test)]
mod tests;
