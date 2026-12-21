use ade_core::{SessionTask, TaskProgress, TaskState};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, SharedString, div};

use crate::steps::{meter, rail, share};
use crate::surface::Card as _;
use crate::tokens::{Type, space, width};
use crate::widgets::inline_icon;

const TITLE: &str = "Biometric unlock on the sign-in screen";
const DOING: &str = "Reading lib/auth/sign_in_screen.dart";
const STEPS: [(&str, TaskState); 4] = [
    ("Add a Biometrics port over local_auth", TaskState::Done),
    (
        "Handle BiometricUnlockRequested in AuthBloc",
        TaskState::Done,
    ),
    (
        "Add the unlock button to SignInScreen",
        TaskState::InProgress,
    ),
    ("Cover the bloc with tests", TaskState::Pending),
];

pub fn steps(cx: &App) -> AnyElement {
    let tasks: Vec<SessionTask> = STEPS
        .iter()
        .map(|(title, state)| {
            let mut task = SessionTask::new(*title);
            task.state = *state;
            task
        })
        .collect();
    let progress = TaskProgress { done: 2, total: 4 };
    h_flex()
        .flex_wrap()
        .items_start()
        .gap(space::S6)
        .child(labelled("folded", card(progress, false, None, cx), cx))
        .child(labelled(
            "open · the current step says what the agent does",
            card(progress, true, Some(rail(&tasks, Some(DOING), cx)), cx),
            cx,
        ))
        .into_any_element()
}

fn card(progress: TaskProgress, open: bool, body: Option<Div>, cx: &App) -> Div {
    let theme = cx.theme();
    v_flex()
        .w(width::SAMPLE)
        .card(cx)
        .gap(space::CARD_GAP)
        .child(div().font_medium().truncate().child(TITLE))
        .child(
            h_flex()
                .gap(space::S3)
                .type_meta()
                .text_color(theme.muted_foreground)
                .child("harbor_app")
                .child(
                    h_flex()
                        .gap(space::S1)
                        .child(meter(share(progress), progress, cx))
                        .child(inline_icon(if open {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        })),
                ),
        )
        .children(body)
}

fn labelled(label: impl Into<SharedString>, sample: impl IntoElement, cx: &App) -> Div {
    v_flex().items_start().gap(space::S2).child(sample).child(
        div()
            .type_caption()
            .text_color(cx.theme().muted_foreground)
            .child(label.into()),
    )
}
