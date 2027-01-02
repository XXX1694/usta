mod add;
mod head;
mod over;
mod phone;
mod routine;
mod task;

use std::sync::Arc;

use ade_core::{QueueStep, QueuedTask, SessionId};
use gpui_kit::{App, Entity, Pixels, Window};

use self::head::{Heading, Top};
use self::task::Line;
use super::away::Away;
use super::fold::Fold;
use super::leaf::Columns;
use super::sections::Item;
use crate::closed::Part;
use crate::cockpit::{Cockpit, HomeKey};
use crate::surface::Joint;
use crate::tokens::home;

pub(super) use add::add_task;
pub(super) use head::{Heading as QueueHead, Top as QueueTop};
pub(super) use over::Over;
pub(super) use routine::Line as RoutineLine;
pub(super) use task::Line as QueueLine;

fn stands_here(task: &QueuedTask, cockpit: &Cockpit) -> bool {
    let is_told_as_a_session = || {
        let session = task.session_id.and_then(|id| cockpit.state().session(id));
        session.is_some_and(|session| !session.archived)
    };
    match task.step {
        QueueStep::Waiting | QueueStep::Preparing | QueueStep::Limited => true,
        step => !step.is_over() && !is_told_as_a_session(),
    }
}

pub(super) fn tells_of(session: SessionId, cockpit: &Cockpit) -> bool {
    let mut tasks = cockpit.state().queue().tasks().iter();
    tasks.any(|task| {
        let is_news = task.step.is_over() && task.seen_at.is_none();
        let is_told_here = is_news || task.step == QueueStep::Limited;
        task.session_id == Some(session) && is_told_here
    })
}

fn may_begin(cockpit: &Cockpit) -> bool {
    let has_worked = cockpit.project_before_any_session().is_none();
    has_worked && cockpit.has_a_queue() && !cockpit.state().projects().is_empty()
}

pub(super) fn listed(cockpit: &Cockpit) -> Vec<Arc<QueuedTask>> {
    let tasks = cockpit.state().queue().tasks().iter();
    tasks
        .filter(|task| stands_here(task, cockpit))
        .cloned()
        .collect()
}

pub(super) fn over(
    cockpit: &Entity<Cockpit>,
    away: &Away,
    key: HomeKey,
    cx: &App,
) -> impl Iterator<Item = Over> + use<> {
    let view = cockpit.read(cx);
    let section = |task: &QueuedTask| match task.ended_at.is_some_and(|at| away.covers(at)) {
        true => HomeKey::Away,
        false => HomeKey::Review,
    };
    let news = view.state().queue().unseen();
    let mut all: Vec<Over> = news
        .filter(|task| section(task) == key)
        .map(|task| Over::of(task, view))
        .collect();
    all.sort_by_key(Over::order);
    all.into_iter()
}

pub(super) fn items(
    cockpit: &Entity<Cockpit>,
    columns: Columns,
    is_open: impl Fn(Fold) -> bool,
    window: &Window,
    cx: &App,
) -> Vec<Item> {
    let view = cockpit.read(cx);
    let tasks = listed(view);
    let all = tasks.len();
    let routines = routines(is_open(Fold::Routines), columns.text, view, window, cx);
    if all == 0 && routines.is_empty() && !may_begin(view) {
        return Vec::new();
    }
    let rest = all.saturating_sub(home::TASKS_AT_ONCE);
    let is_whole = is_open(Fold::Queue);
    let shown = match is_whole {
        true => all,
        false => home::TASKS_AT_ONCE,
    };
    let mut items = vec![Item::Queue(Heading::of(view, all))];
    let top = (all > 0).then(|| Top::of(cockpit, columns, window, cx));
    items.extend(top.map(Item::QueueTop));
    let lines = tasks.into_iter().take(shown).enumerate();
    let room = columns.text;
    let line = |(at, task): (usize, Arc<QueuedTask>)| {
        Item::Task(Line::of(&task, (at + 1, all), room, view, window, cx))
    };
    items.extend(lines.map(line));
    items.extend((rest > 0).then(|| Item::More(Fold::Queue, (!is_whole).then_some(rest))));
    items.push(Item::AddTask(match all {
        0 => Joint::Alone,
        _ => Joint::Bottom,
    }));
    items.extend(routines);
    items
}

fn routines(
    is_whole: bool,
    room: Pixels,
    cockpit: &Cockpit,
    window: &Window,
    cx: &App,
) -> Vec<Item> {
    let known = cockpit.state().queue().routines();
    let all = known.len();
    if all == 0 || !Part::Schedule.is_open() {
        return Vec::new();
    }
    let rest = all.saturating_sub(home::ROUTINES_AT_ONCE);
    let shown = all - if is_whole { 0 } else { rest };
    let lines = known.iter().take(shown).enumerate();
    let lines = lines.map(|(at, routine)| {
        let joint = Joint::at(at, shown + usize::from(rest > 0));
        Item::Routine(RoutineLine::of((routine, joint), room, cockpit, window, cx))
    });
    let more = || Item::More(Fold::Routines, (!is_whole).then_some(rest));
    let heading = std::iter::once(Item::Routines);
    heading.chain(lines).chain((rest > 0).then(more)).collect()
}
