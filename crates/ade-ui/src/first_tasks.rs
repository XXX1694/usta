use ade_core::{AgentKind, SessionId, TaskSession};
use ade_project::first_tasks;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Role, TestSupportExt, div};

use crate::cockpit::Cockpit;
use crate::fill;
use crate::ids;
use crate::tokens::{Type, space};
use crate::words::Words as _;

const NAME: &str = "First tasks to try";
const LEAD: &str = "For example";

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

fn example(
    at: usize,
    task: &'static str,
    session: SessionId,
    cockpit: &Entity<Cockpit>,
    cx: &App,
) -> Button {
    let cockpit = cockpit.clone();
    Button::new(ids::first_task(at))
        .label(task)
        .word(fill::control(), cx)
        .font_normal()
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| {
                cockpit.offer_draft(session, task.to_owned(), cx);
            });
        })
}

pub(crate) fn examples(
    cockpit: &Entity<Cockpit>,
    session: &TaskSession,
    cx: &App,
) -> Option<AnyElement> {
    if session.agent != AgentKind::Claude {
        return None;
    }
    let tasks = offered(cockpit, session, cx);
    let lead = div()
        .type_note()
        .text_color(cx.theme().muted_foreground)
        .child(LEAD);
    Some(
        v_flex()
            .id(ids::FIRST_TASKS)
            .role(Role::Group)
            .aria_label(NAME)
            .items_center()
            .gap(space::S1)
            .child(lead)
            .children(
                tasks
                    .into_iter()
                    .enumerate()
                    .map(|(at, task)| example(at, task, session.id, cockpit, cx)),
            )
            .test_support()
            .into_any_element(),
    )
}
