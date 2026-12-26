use ade_core::{AgentKind, ProjectId, TaskSession};
use ade_project::first_tasks;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Hsla, Role, SharedString, TestSupportExt, div};

use crate::cockpit::Cockpit;
use crate::tokens::{Type, press, size, space};
use crate::widgets::{ROW_GROUP, inline_icon};
use crate::words::Words as _;
use crate::{fill, ids, new_session};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Look {
    pub is_roomy: bool,
    pub steps_back: bool,
    pub lights_up: bool,
}

impl Look {
    pub(crate) fn ink(self, bright: Hsla, cx: &App) -> Hsla {
        match self.steps_back {
            true => cx.theme().muted_foreground,
            false => bright,
        }
    }
}

fn offered(cockpit: &Entity<Cockpit>, project: Option<ProjectId>, cx: &App) -> [&'static str; 3] {
    let view = cockpit.read(cx);
    let stack = project
        .and_then(|project| view.state().project(project))
        .and_then(|project| project.stack.as_deref());
    let empty = project
        .and_then(|project| view.setup(project))
        .is_some_and(|setup| setup.empty);
    first_tasks(stack, empty)
}

#[derive(Clone, Copy)]
enum Press {
    Starts,
    Adds { is_told: bool },
}

fn row(at: usize, task: &'static str, press: Press, lights_up: bool, cx: &App) -> Button {
    let starts = matches!(press, Press::Starts);
    let is_told = matches!(press, Press::Adds { is_told: true });
    let line = h_flex()
        .flex_1()
        .min_w_0()
        .gap(space::S3)
        .child(
            div()
                .when(!starts, |words| words.flex_1())
                .min_w_0()
                .text_left()
                .whitespace_normal()
                .child(task),
        )
        .when(starts, |line| {
            let leads = inline_icon(IconName::ChevronRight).flex_none();
            line.gap(space::S1).child(leads.text_color(fill::idle(cx)))
        })
        .children(is_told.then(|| {
            div()
                .flex_none()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .invisible()
                .group_hover(ROW_GROUP, |adds| adds.visible())
                .child(say::panel::add_to_message())
        }));
    let ink = cx.theme().muted_foreground;
    Button::new(ids::first_task(at))
        .when(lights_up, |row| row.group(ROW_GROUP))
        .word_once_moved(lights_up, ink, cx)
        .w_full()
        .h_auto()
        .min_h(size::ROW_LG)
        .py(space::S1)
        .font_normal()
        .child(line)
}

fn group(rows: impl Iterator<Item = Button>) -> AnyElement {
    v_flex()
        .id(ids::FIRST_TASKS)
        .role(Role::Group)
        .aria_label(say::window::first_tasks_to_try())
        .mx(-press::PAD)
        .children(rows.map(|row| div().w_full().child(row)))
        .test_support()
        .into_any_element()
}

pub(crate) fn before_a_session(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    cx: &App,
) -> AnyElement {
    let tasks = offered(cockpit, Some(project), cx).into_iter().enumerate();
    group(tasks.map(|(at, task)| {
        let cockpit = cockpit.clone();
        row(at, task, Press::Starts, true, cx)
            .accessibility_label(task)
            .on_click(move |_, window, cx| {
                new_session::open_with_a_task(&cockpit, project, task, window, cx);
            })
    }))
}

pub(crate) fn examples(
    cockpit: &Entity<Cockpit>,
    session: &TaskSession,
    look: Look,
    cx: &App,
) -> Option<AnyElement> {
    if session.agent != AgentKind::Claude {
        return None;
    }
    let session_id = session.id;
    let tasks = offered(cockpit, session.project_id, cx)
        .into_iter()
        .enumerate();
    let adds = say::panel::add_to_message();
    Some(group(tasks.map(|(at, task)| {
        let cockpit = cockpit.clone();
        let press = Press::Adds {
            is_told: look.is_roomy,
        };
        row(at, task, press, look.lights_up, cx)
            .accessibility_label(SharedString::from(format!("{adds}: {task}")))
            .on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.offer_draft(session_id, task.to_owned(), cx);
                });
            })
    })))
}
