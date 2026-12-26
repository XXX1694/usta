use ade_core::asked::revealed;
use ade_core::{DiffStat, LineOfWork, Request, SessionTask, TaskSession};
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, SharedString, div};

use super::drawn::{Sign, sign_of, sign_of_the_last, waits};
use super::hunt;
use crate::cockpit::{Cockpit, hour};
use crate::evidence::parted;
use crate::signal::{Around, changed, judged};
use crate::steps;
use crate::tokens::{Type, space, workline as token};

const LONGEST_SUBJECT: usize = 120;

pub(super) struct Told {
    words: SharedString,
    facts: SharedString,
    commit: Option<SharedString>,
    steps: Vec<SessionTask>,
}

fn said_of(
    session: &TaskSession,
    request: &Request,
    is_last: bool,
    cockpit: &Cockpit,
) -> Option<String> {
    let around = is_last.then(|| Around::of(session, cockpit));
    let judged = around.as_ref().and_then(judged);
    let judged = judged.filter(|judged| judged.decides(session.gate_status));
    let said = judged.map(|judged| judged.evidence.line.clone());
    let said = said.or_else(|| request.said())?;
    Some(say::small(&parted(&said).0))
}

fn change_of(request: &Request) -> Option<String> {
    let (files, added, removed) = request.change();
    let diff = DiffStat {
        added,
        removed,
        files: u32::try_from(files).unwrap_or(u32::MAX),
    };
    let named = (files > 0).then(|| say::count::files(files))?;
    Some(match changed(diff) {
        Some(lines) => format!("{named} {lines}"),
        None => named,
    })
}

fn commit_of(request: &Request) -> Option<String> {
    Some(match request.commit()? {
        Some(subject) => say::line::commit(shown_subject(subject)),
        None => say::line::a_commit().to_owned(),
    })
}

fn shown_subject(subject: &str) -> String {
    let subject: String = subject.chars().take(LONGEST_SUBJECT).collect();
    revealed(&subject).into_owned()
}

fn facts(session: &TaskSession, line: &LineOfWork, at: usize, cockpit: &Cockpit) -> Vec<String> {
    let requests = line.requests();
    let Some(request) = requests.get(at) else {
        return Vec::new();
    };
    let is_last = at + 1 == requests.len();
    let sign = match is_last {
        true => sign_of_the_last(session, request, cockpit),
        false => sign_of(request),
    };
    let mut facts = vec![hour(request.at)];
    let sought = cockpit.hunted(session.id);
    if let Some(said) = sought.and_then(|hunted| hunt::said_of(hunted, line, at)) {
        facts.push(said.to_owned());
        facts.extend(change_of(request));
        return facts;
    }
    let plan = session.task_progress();
    match sign {
        Sign::Undone => {
            facts.push(say::line::files_returned().to_owned());
            return facts;
        }
        Sign::Now if waits(session, cockpit) => facts.push(say::small(say::night::waits())),
        Sign::Now if plan.done < plan.total => {
            facts.push(say::line::step_of(plan.done + 1, plan.total));
        }
        Sign::Now => facts.push(say::small(say::night::works())),
        Sign::Passed | Sign::Fell => facts.extend(said_of(session, request, is_last, cockpit)),
        Sign::NotChecked if is_last || request.is_proven() => {
            facts.push(say::line::not_checked().to_owned());
        }
        Sign::NotChecked | Sign::Said => {}
    }
    facts.extend(change_of(request));
    facts
}

pub(super) fn spoken(
    session: &TaskSession,
    line: &LineOfWork,
    at: usize,
    cockpit: &Cockpit,
) -> Option<SharedString> {
    let requests = line.requests();
    let request = requests.get(at)?;
    let place = say::line::request_of(at + 1, requests.len());
    let words = request.words.trim_end_matches(['.', '?', '!']);
    let mut facts = facts(session, line, at, cockpit);
    facts.extend(commit_of(request));
    Some(format!("{place}. {words}. {}", facts.join(", ")).into())
}

impl Told {
    pub(super) fn of(
        session: &TaskSession,
        line: &LineOfWork,
        at: usize,
        cockpit: &Cockpit,
    ) -> Option<Self> {
        let request = line.requests().get(at)?;
        let is_last = at + 1 == line.requests().len();
        let is_going = is_last && sign_of_the_last(session, request, cockpit) == Sign::Now;
        let plan = session.task_progress();
        let steps = match is_going && plan.done < plan.total {
            true => session.tasks.clone(),
            false => Vec::new(),
        };
        Some(Self {
            words: request.words.clone().into(),
            facts: facts(session, line, at, cockpit).join(" · ").into(),
            commit: commit_of(request).map(SharedString::from),
            steps,
        })
    }

    pub(super) fn of_the_folded(words: String) -> Self {
        Self {
            words: words.into(),
            facts: SharedString::default(),
            commit: None,
            steps: Vec::new(),
        }
    }

    pub(super) fn drawn(self, cx: &App) -> Div {
        let quiet = cx.theme().muted_foreground;
        let facts = (!self.facts.is_empty()).then_some(self.facts);
        let line = |text: SharedString| {
            div()
                .w_full()
                .truncate()
                .type_meta()
                .tabular()
                .text_color(quiet)
                .child(text.clone())
                .test_text(text)
        };
        let steps = (!self.steps.is_empty()).then(|| steps::list(&self.steps, cx).pt(space::S1));
        v_flex()
            .w_full()
            .gap(space::S1)
            .child(
                div()
                    .w_full()
                    .type_body()
                    .text_ellipsis()
                    .line_clamp(token::MOST_WORDS)
                    .child(self.words.clone())
                    .test_text(self.words),
            )
            .children(facts.map(line))
            .children(self.commit.map(line))
            .children(steps)
    }
}
