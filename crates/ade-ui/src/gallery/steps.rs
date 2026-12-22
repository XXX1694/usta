use ade_core::{SessionTask, TaskState};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use crate::steps::rail;
use crate::tokens::width;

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
    div()
        .w(width::SAMPLE)
        .child(rail(&tasks, Some(DOING), cx))
        .into_any_element()
}
