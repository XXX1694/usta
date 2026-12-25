use ade_core::{AgentKind, SessionId, TaskSession};
use ade_project::first_tasks;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Hsla, Role, SharedString, TestSupportExt, div};

use crate::cockpit::Cockpit;
use crate::ids;
use crate::tokens::{Type, press, size, space};
use crate::widgets::ROW_GROUP;
use crate::words::Words as _;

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

fn offered(cockpit: &Entity<Cockpit>, session: &TaskSession, cx: &App) -> [&'static str; 3] {
    let view = cockpit.read(cx);
    let project = session.project_id;
    let stack = project
        .and_then(|project| view.state().project(project))
        .and_then(|project| project.stack.as_deref());
    let empty = project
        .and_then(|project| view.setup(project))
        .is_some_and(|setup| setup.empty);
    first_tasks(stack, empty)
}

fn row(
    at: usize,
    task: &'static str,
    session: SessionId,
    look: Look,
    cockpit: &Entity<Cockpit>,
    cx: &App,
) -> Button {
    let cockpit = cockpit.clone();
    let line = h_flex()
        .flex_1()
        .min_w_0()
        .gap(space::S3)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_left()
                .whitespace_normal()
                .child(task),
        )
        .children(look.is_roomy.then(|| {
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
        .accessibility_label(SharedString::from(format!(
            "{}: {task}",
            say::panel::add_to_message()
        )))
        .when(look.lights_up, |row| row.group(ROW_GROUP))
        .word_once_moved(look.lights_up, ink, cx)
        .w_full()
        .h_auto()
        .min_h(size::ROW_LG)
        .py(space::S1)
        .font_normal()
        .child(line)
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| {
                cockpit.offer_draft(session, task.to_owned(), cx);
            });
        })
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
    let tasks = offered(cockpit, session, cx).into_iter().enumerate();
    let rows = tasks.map(|(at, task)| {
        div()
            .w_full()
            .child(row(at, task, session.id, look, cockpit, cx))
    });
    Some(
        v_flex()
            .id(ids::FIRST_TASKS)
            .role(Role::Group)
            .aria_label(say::window::first_tasks_to_try())
            .mx(-press::PAD)
            .children(rows)
            .test_support()
            .into_any_element(),
    )
}
