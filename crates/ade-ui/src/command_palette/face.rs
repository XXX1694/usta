use std::rc::Rc;
use std::sync::Arc;

use ade_core::{AgentKind, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Action, App, Div, SharedString, Window, div};

use crate::key_caps::key_caps;
use crate::sidebar::quiet_logo;
use crate::signal::{self, Line, Sign};
use crate::tokens::{Type, size, space, width};
use crate::widgets::row_icon;

const PLACE: &str = "palette";

#[derive(Clone)]
pub(super) enum Face {
    Session {
        session: Arc<TaskSession>,
        line: Rc<Line>,
        project: Option<SharedString>,
    },
    Earlier {
        agent: AgentKind,
        project: Option<SharedString>,
        age: SharedString,
    },
    Project {
        stack: Option<String>,
        folder: Option<SharedString>,
    },
    Command {
        icon: IconName,
        aside: Option<SharedString>,
        action: fn() -> Box<dyn Action>,
    },
}

fn state_of(line: &Line, cx: &App) -> Div {
    let word = match line.sign {
        Sign::NeedsYou => Some(say::signal::wait_for_you().to_owned()),
        Sign::Ready => Some(say::signal::ready().to_owned()),
        Sign::Failed => line.text.clone(),
        _ => None,
    };
    div()
        .flex_none()
        .w(width::LANE_STATE)
        .truncate()
        .text_right()
        .text_color(cx.theme().muted_foreground)
        .children(word)
}

impl Face {
    pub(super) fn row(&self, label: &SharedString, window: &Window, cx: &App) -> Div {
        let quiet = cx.theme().muted_foreground;
        let aside = |text: SharedString| {
            div()
                .flex_none()
                .max_w(width::NAME)
                .truncate()
                .text_color(quiet)
                .child(text)
        };
        let (mark, end) = match self {
            Face::Session {
                session,
                line,
                project,
            } => (
                signal::mark(session, line.sign, true, PLACE, cx),
                h_flex()
                    .children(project.clone().map(aside))
                    .child(state_of(line, cx)),
            ),
            Face::Earlier {
                agent,
                project,
                age,
            } => (
                signal::ended(*agent, cx),
                h_flex().children(project.clone().map(aside)).child(
                    div()
                        .flex_none()
                        .w(width::LANE_STATE)
                        .text_right()
                        .text_color(quiet)
                        .child(age.clone()),
                ),
            ),
            Face::Project { stack, folder } => (
                quiet_logo(stack.as_deref(), cx).into_any_element(),
                h_flex().children(folder.clone().map(aside)),
            ),
            Face::Command {
                icon,
                aside: said,
                action,
            } => (
                row_icon(*icon).text_color(quiet).into_any_element(),
                h_flex()
                    .children(said.clone().map(aside))
                    .children(key_caps(action().as_ref(), window, cx)),
            ),
        };
        h_flex()
            .flex_1()
            .min_w_0()
            .h(size::TITLE_LINE)
            .gap(space::S3)
            .child(mark)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_body()
                    .child(label.clone()),
            )
            .child(end.flex_none().type_meta())
    }
}
