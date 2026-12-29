use std::sync::Arc;
use std::time::Instant;

use ade_core::{AgentStatus, Project, ProjectId, TaskSession};
use ade_words as say;
use chrono::{DateTime, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Entity, Pixels, SharedString, TestSupportExt, Window, div};

use super::flow::hanging;
use super::keys::{Keys, Spot};
use super::leaf::{Columns, Leaf};
use super::line::{
    beside, last_place, line_frame, logo, named, sign, under_the_pointer, with_room,
};
use crate::cockpit::{Cockpit, nothing_was_said};
use crate::fault::sign_in_a_list;
use crate::fill;
use crate::format::{age, is_now};
use crate::motion::{self, Reveal};
use crate::tokens::{Type, island, size, space};
use crate::widgets::inline_icon;
use crate::words::Words as _;
use crate::{ids, new_session, session_menu};

const PLACE: &str = "home-project";

pub(super) fn has_a_fault(cockpit: &Cockpit, project: ProjectId) -> bool {
    let fault = cockpit.fault_of_project(project);
    fault.is_some_and(|fault| fault.waits)
}

#[derive(Clone, Copy, Default)]
pub(super) struct Shelf {
    open: bool,
    since: Option<Instant>,
}

pub(super) struct Quiet {
    projects: Vec<(Arc<Project>, Option<Arc<TaskSession>>)>,
    shelf: Entity<Shelf>,
    columns: Columns,
    always: bool,
}

impl Quiet {
    pub(super) fn of(
        cockpit: &Entity<Cockpit>,
        columns: Columns,
        (always, told_above): (bool, Option<ProjectId>),
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let shelf = window.use_keyed_state(ids::HOME_SHELF, cx, |_, _| Shelf::default());
        let quiet = cockpit.read(cx).state().quiet_projects();
        let projects = quiet
            .into_iter()
            .filter(|(project, _)| Some(project.id) != told_above)
            .map(|(project, last)| (Arc::clone(project), last.cloned()));
        Self {
            projects: projects.collect(),
            shelf,
            columns,
            always,
        }
    }

    pub(super) fn spots(&self, cx: &App) -> Vec<Spot> {
        let folds = !self.always && !self.projects.is_empty();
        let shown = self.always || self.shelf.read(cx).open;
        let projects = self.projects.iter().filter(|_| shown);
        folds
            .then_some(Spot::Projects)
            .into_iter()
            .chain(projects.map(|(project, _)| Spot::Project(project.id)))
            .collect()
    }

    fn rows(
        &self,
        cockpit: &Entity<Cockpit>,
        keys: &Keys,
        now: DateTime<Utc>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let lines = self.projects.iter().map(|(project, last)| {
            let of = (project, last.as_ref());
            let line = project_line(cockpit, keys, self.columns, of, now, window, cx);
            with_room(a_line(), line).into_any_element()
        });
        lines.collect()
    }

    pub(super) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        keys: &Keys,
        now: DateTime<Utc>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        if self.projects.is_empty() {
            return None;
        }
        let whole = v_flex().id(ids::HOME_PROJECTS).w_full();
        if self.always {
            let rows = self.rows(cockpit, keys, now, window, cx);
            return Some(whole.children(rows).test_support().into_any_element());
        }
        let Shelf { open, since } = *self.shelf.read(cx);
        let reveal = Reveal::new(&ids::HOME_QUIET.into(), open, since, window, cx);
        let rows = reveal.shown().then(|| {
            let rows = self.rows(cockpit, keys, now, window, cx);
            let natural = a_line() * rows.len() as f32;
            hanging(|body| reveal.clip(body, natural), rows)
        });
        let fold = self.fold_line(open, keys, window, cx);
        let whole = whole.child(with_room(a_line(), fold)).children(rows);
        Some(whole.test_support().into_any_element())
    }

    fn fold_line(
        &self,
        open: bool,
        keys: &Keys,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let told = SharedString::from(say::home::quiet_projects(self.projects.len()));
        let shelf = self.shelf.clone();
        let press = move |_: &mut Window, cx: &mut App| {
            let at = motion::now(cx);
            shelf.update(cx, |shelf, cx| {
                let open = !shelf.open;
                let since = Some(motion::turned_at(open, shelf.since, at));
                *shelf = Shelf { open, since };
                cx.notify();
            });
        };
        let chevron = inline_icon(match open {
            true => IconName::ChevronDown,
            false => IconName::ChevronRight,
        })
        .text_color(fill::idle(cx));
        let row = h_flex().id(ids::HOME_QUIET).size_full();
        let row = keys
            .walkable(row, Spot::Projects, told.clone(), press, cx)
            .cursor_pointer()
            .aria_expanded(open)
            .pl(space::S1)
            .gap(space::S1)
            .type_body()
            .text_color(cx.theme().muted_foreground)
            .child(told)
            .child(chevron)
            .test_support()
            .map(|row| keys.stop(Spot::Projects, row, cx));
        line_frame(
            ids::HOME_QUIET_LINE.into(),
            size::ROW_LG.px(),
            keys,
            Spot::Projects,
            window,
            cx,
        )
        .child(row)
    }
}

fn a_line() -> Pixels {
    size::ROW_LG.px() + island::GAP
}

fn ended(last: &TaskSession, now: DateTime<Utc>) -> String {
    let age = age(last.updated_at, now);
    let is_new = is_now(last.updated_at, now);
    let has_failed = last.agent_status == AgentStatus::Failed;
    match &last.trouble {
        Some(trouble) if has_failed => {
            let brief = trouble.cause.said();
            match is_new {
                true => brief,
                false => say::home::told_ago(brief, age),
            }
        }
        _ if nothing_was_said(last) => say::signal::not_started().to_owned(),
        _ if has_failed && is_new => say::home::failed_now().to_owned(),
        _ if has_failed => say::home::failed_ago(age),
        _ => age,
    }
}

fn project_line(
    cockpit: &Entity<Cockpit>,
    keys: &Keys,
    columns: Columns,
    (project, last): (&Arc<Project>, Option<&Arc<TaskSession>>),
    now: DateTime<Utc>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id = project.id;
    let spot = Spot::Project(id);
    let here = keys.is_here(spot, cx);
    let acts = keys.acts(spot, window, cx);
    let fault = cockpit
        .read(cx)
        .fault_of_project(id)
        .filter(|fault| fault.waits);
    let said = match (&fault, last) {
        (Some(fault), _) => fault.headline().to_owned(),
        (None, Some(_)) if columns.leaf == Leaf::Plain => String::new(),
        (None, Some(last)) => last.shown_title().to_owned(),
        (None, None) => say::home::no_sessions_yet().to_owned(),
    };
    let ink = cx.theme().foreground;
    let shown = last.map(|last| last.id);
    let resumable = shown
        .filter(|_| fault.is_none())
        .filter(|last| cockpit.read(cx).can_resume(*last, cx));
    let resume = resumable.map(|last| {
        let resume = cockpit.clone();
        let button = Button::new(ids::home_resume(last))
            .label(say::session_menu::resume())
            .word(ink, cx)
            .tab_stop(here)
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                resume.update(cx, |cockpit, cx| cockpit.resume_session(last, window, cx));
            });
        under_the_pointer(acts, button)
    });
    let mend = fault.is_some().then(|| {
        let mender = cockpit.clone();
        Button::new(ids::home_mend(id))
            .label(say::home::repair())
            .word(ink, cx)
            .tab_stop(here)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                mender.update(cx, |cockpit, cx| cockpit.open_project(id, cx));
            })
    });
    let begin = (last.is_none() && fault.is_none()).then(|| {
        let begin = cockpit.clone();
        let button = Button::new(ids::home_begin(id))
            .label(say::commands::new_session())
            .word(ink, cx)
            .on_click(move |_, window, cx| {
                new_session::open(&begin, Some(id), window, cx);
            });
        under_the_pointer(acts, keys.button(spot, button, cx))
    });
    let mark = match &fault {
        Some(fault) => sign_in_a_list(ids::GROUND_ON_HOME, fault, cx),
        None => logo(project, cx).into_any_element(),
    };
    let when = last.map(|last| quiet_clock(ended(last, now), cx));
    let inside = h_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .gap(space::S4)
        .child(named(project.name.clone(), columns.title))
        .child(beside(Some(said.into()), cx))
        .children(resume)
        .children(mend)
        .children(begin)
        .children(shown.map(|last| last_place(cockpit, (last, PLACE), acts, when)));
    let frame = line_frame(
        ids::home_project(id),
        size::ROW_LG.px(),
        keys,
        spot,
        window,
        cx,
    );
    let Some(last) = shown else {
        let row = h_flex().id(ids::home_project_row(id)).size_full();
        let row = keys.sighted(row, spot, cx).child(sign(mark)).child(inside);
        return frame.child(row).test_support().into_any_element();
    };
    let read = cockpit.clone();
    let press = move |_: &mut Window, cx: &mut App| {
        read.update(cx, |cockpit, cx| cockpit.open_session(last, cx));
    };
    let row = h_flex().id(ids::session_menu(PLACE, last)).size_full();
    let row = keys
        .walkable(row, spot, project.name.clone().into(), press, cx)
        .cursor_pointer()
        .child(sign(mark))
        .child(inside)
        .test_support();
    frame
        .child(
            keys.stop(spot, row, cx)
                .context_menu(session_menu::menu(cockpit, last))
                .occlude(true),
        )
        .test_support()
        .into_any_element()
}

fn quiet_clock(said: String, cx: &App) -> AnyElement {
    let clock: Div = div()
        .type_meta()
        .tabular()
        .text_color(fill::idle(cx))
        .child(SharedString::from(said));
    clock.into_any_element()
}

#[cfg(test)]
mod tests {
    use ade_core::{Cause, Trouble};
    use chrono::TimeDelta;

    use super::*;

    #[test]
    fn a_trouble_is_not_run_together_with_its_time() {
        let mut last = TaskSession::new("Totals", "fix the total", "/work/shop");
        last.agent_status = AgentStatus::Failed;
        last.trouble = Some(Trouble::new(Cause::Cut));
        let after = |minutes| last.updated_at + TimeDelta::minutes(minutes);
        assert_eq!(ended(&last, after(0)), "Usta closed while it worked");
        assert_eq!(
            ended(&last, after(5)),
            "Usta closed while it worked, 5m ago"
        );
    }

    #[test]
    fn a_plain_end_keeps_its_time_beside_it() {
        let mut last = TaskSession::new("Totals", "fix the total", "/work/shop");
        last.agent_status = AgentStatus::Failed;
        let after = |minutes| last.updated_at + TimeDelta::minutes(minutes);
        assert_eq!(ended(&last, after(0)), "Failed just now");
        assert_eq!(ended(&last, after(5)), "Failed 5m ago");
    }
}
