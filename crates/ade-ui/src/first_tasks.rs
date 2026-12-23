use ade_core::{AgentKind, SessionId, TaskSession};
use ade_project::first_tasks;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Role, SharedString, TestSupportExt, div};

use crate::cockpit::Cockpit;
use crate::fill;
use crate::ids;
use crate::tokens::{Type, press, size, space};
use crate::widgets::{ROW_GROUP, row_icon};
use crate::words::Words as _;

const NAME: &str = "First tasks to try";
const ADDS: &str = "Add to message";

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
    is_roomy: bool,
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
        .children(is_roomy.then(|| {
            div()
                .flex_none()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .invisible()
                .group_hover(ROW_GROUP, |adds| adds.visible())
                .child(ADDS)
        }))
        .child(
            row_icon(IconName::Plus)
                .flex_none()
                .text_color(fill::idle(cx)),
        );
    Button::new(ids::first_task(at))
        .group(ROW_GROUP)
        .accessibility_label(SharedString::from(format!("{ADDS}: {task}")))
        .word(fill::control(), cx)
        .w_full()
        .h_auto()
        .min_h(size::ROW_XL)
        .py(space::S2)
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
    is_roomy: bool,
    cx: &App,
) -> Option<AnyElement> {
    if session.agent != AgentKind::Claude {
        return None;
    }
    let line = cx.theme().border;
    let tasks = offered(cockpit, session, cx).into_iter().enumerate();
    let rows = tasks.map(|(at, task)| {
        div()
            .w_full()
            .border_b_1()
            .border_color(line)
            .child(row(at, task, session.id, is_roomy, cockpit, cx))
    });
    Some(
        v_flex()
            .id(ids::FIRST_TASKS)
            .role(Role::Group)
            .aria_label(NAME)
            .mx(-press::PAD)
            .children(rows)
            .test_support()
            .into_any_element(),
    )
}
