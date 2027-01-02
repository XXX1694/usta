mod bars;
pub(crate) mod picture;
mod rung;
mod said;
mod scale;
mod top;
mod work;

use std::rc::Rc;
use std::sync::Arc;

use ade_core::timeline::file_name;
use ade_core::{QueueStep, QueueTaskId, QueuedTask, SessionId, Stretch, time};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Pixels, Window};

use super::away::Away;
use super::fold::{Fold, Unfolded};
use super::leaf::Columns;
use super::sections::Item;
use crate::cockpit::{Absence, Cockpit};
use crate::glance::{Glance, Hand, glance};
use crate::ids;
use crate::queue::morning;
use crate::surface::Joint;
use crate::tokens::{home, night};
use scale::{Scale, end};

pub(super) use rung::Rung;
pub(super) use said::{beside_a_button, holds};
pub(super) use top::Top;

const LEAST: usize = 2;

pub(super) struct Ladder {
    rungs: Vec<Rung>,
    top: Top,
    sessions: Vec<SessionId>,
    is_low: bool,
}

fn name_wide(text: Pixels) -> Pixels {
    (text * night::NAME_SHARE).max(home::NAME.px())
}

fn stands_here(task: &QueuedTask, absence: Absence) -> bool {
    match task.step {
        QueueStep::Starting | QueueStep::Working | QueueStep::Asked | QueueStep::Checking => {
            let began = task.started_at.filter(|_| task.session_id.is_some());
            began.is_some_and(|at| at <= absence.ended_at())
        }
        step if step.is_over() => {
            let is_news = task.seen_at.is_none();
            is_news && task.ended_at.is_some_and(|at| absence.covers(at))
        }
        _ => false,
    }
}

fn runs_of(task: &QueuedTask, cockpit: &Cockpit) -> Vec<Stretch> {
    let morning = cockpit.state().queue().morning(task.id);
    if let Some(morning) = morning.filter(|_| task.step.is_over()) {
        return morning.stretches.clone();
    }
    let until = match task.step {
        QueueStep::Asked => task.changed_at,
        _ => time::now(),
    };
    let began = task.started_at.filter(|_| !task.step.is_over());
    let run = began.map(|began_at| Stretch {
        began_at,
        ended_at: until.max(began_at),
        is_after_a_limit: false,
    });
    run.into_iter().collect()
}

pub(super) fn opened(window: &mut Window, cx: &mut App) -> Entity<Option<QueueTaskId>> {
    window.use_keyed_state(ids::HOME_NIGHT_OPENED, cx, |_, _| None)
}

pub(super) fn under_the_pointer(window: &mut Window, cx: &mut App) -> (Glance, Hand) {
    glance(&ids::HOME_NIGHT_GLANCE.into(), window, cx)
}

pub(super) fn sheet(
    rows: Vec<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    if rows.is_empty() {
        return None;
    }
    let (_, hand) = under_the_pointer(window, cx);
    let sheet = v_flex().id(ids::HOME_NIGHT).flex_none().w_full();
    Some(hand.follows(sheet).children(rows).into_any_element())
}

impl Ladder {
    pub(super) fn of(
        cockpit: &Entity<Cockpit>,
        away: &Away,
        columns: Columns,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Self> {
        let absence = away.absence()?;
        let view = cockpit.read(cx);
        let tasks = view.state().queue().tasks().iter();
        let mut tasks: Vec<(Arc<QueuedTask>, Vec<Stretch>)> = tasks
            .filter(|task| stands_here(task, absence))
            .map(|task| (Arc::clone(task), runs_of(task, view)))
            .collect();
        let has_run = |(_, runs): &&(Arc<QueuedTask>, Vec<Stretch>)| !runs.is_empty();
        let is_news = tasks.iter().any(|(task, _)| task.step.is_over());
        if !is_news || tasks.iter().filter(has_run).count() < LEAST {
            return None;
        }
        tasks.sort_by_key(|(task, runs)| {
            let began = runs.first().map(|run| run.began_at);
            (began.or(task.ended_at), task.position)
        });
        let runs: Vec<&[Stretch]> = tasks.iter().map(|(_, runs)| &runs[..]).collect();
        let scale = Rc::new(Scale::of(&runs, end(absence.ended_at(), time::now()))?);
        let sessions = tasks.iter().filter(|(task, _)| !task.step.is_over());
        let sessions = sessions.filter_map(|(task, _)| task.session_id).collect();
        let open = *opened(window, cx).read(cx);
        let view = cockpit.read(cx);
        let queued = view.state().queue();
        let over = tasks.iter().filter(|(task, _)| task.step.is_over());
        let files = over.filter_map(|(task, _)| {
            let morning = queued.morning(task.id).map(|morning| &**morning);
            morning::secret(morning).map(file_name)
        });
        let said = said::wide(files, columns, window, cx);
        let rungs = tasks.iter().map(|(task, runs)| {
            let is_open = open == Some(task.id);
            Rung::of(
                (task, runs),
                &scale,
                (columns, said),
                is_open,
                (view, window, cx),
            )
        });
        let rungs = rungs.collect();
        let top = Top::of(scale, away.when(), (columns.leaf, said));
        Some(Self {
            rungs,
            top,
            sessions,
            is_low: columns.is_low,
        })
    }

    pub(super) fn tells_of(&self, session: SessionId) -> bool {
        self.sessions.contains(&session)
    }

    pub(super) fn items(self, window: &mut Window, cx: &mut App) -> Vec<Item> {
        let is_open = Unfolded::kept(window, cx).read(cx).has(Fold::Night);
        let all = self.rungs.len();
        let can_be_folded = |rung: &Rung| self.is_low && rung.can_be_folded();
        let quiet = self.rungs.iter().filter(|rung| can_be_folded(rung)).count();
        let folds = quiet >= night::LEAST_TO_FOLD && quiet < all;
        let shown = self
            .rungs
            .iter()
            .filter(|rung| !folds || !can_be_folded(rung));
        let shown: Vec<Rung> = shown.take(night::ROWS_AT_ONCE).cloned().collect();
        let rest = all - shown.len();
        let shown = match is_open {
            true => self.rungs,
            false => shown,
        };
        let last = match rest {
            0 => shown.len().checked_sub(1),
            _ => None,
        };
        let more = (rest > 0).then(|| Item::More(Fold::Night, (!is_open).then_some(rest)));
        let rungs = shown.into_iter().enumerate().map(|(at, rung)| {
            let joint = match Some(at) == last {
                true => Joint::Bottom,
                false => Joint::Middle,
            };
            Item::Rung(rung.joined(joint))
        });
        let top = std::iter::once(Item::NightTop(self.top));
        top.chain(rungs).chain(more).collect()
    }
}
