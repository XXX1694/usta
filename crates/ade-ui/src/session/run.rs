use ade_core::SessionId;
use gpui_kit::assets::IconName;
use gpui_kit::component::Sizable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::{App, Entity};

use crate::cockpit::{Cockpit, RunState};
use crate::ids;

pub(crate) fn run_button(cockpit: &Entity<Cockpit>, session: SessionId, cx: &App) -> Button {
    let state = cockpit.read(cx).run_state(session, cx);
    let target = cockpit.clone();
    let button = Button::new(ids::SESSION_RUN).ghost().small();
    match state {
        RunState::NoCommand => button
            .icon(IconName::Play)
            .tooltip("Set a dev command to run this project")
            .on_click(move |_, _, cx| {
                target.update(cx, |cockpit, cx| cockpit.open_session_project(session, cx));
            }),
        RunState::Unreviewed => button
            .icon(IconName::Play)
            .tooltip("Review the dev command that came with the project")
            .on_click(move |_, _, cx| {
                target.update(cx, |cockpit, cx| cockpit.open_session_project(session, cx));
            }),
        RunState::Idle(command) => button
            .icon(IconName::Play)
            .tooltip(format!("Run {command}"))
            .on_click(move |_, window, cx| {
                target.update(cx, |cockpit, cx| {
                    cockpit.run_dev(session, window, cx);
                });
            }),
        RunState::Running(command) => button
            .icon(IconName::Square)
            .tooltip(format!("Stop {command}"))
            .on_click(move |_, _, cx| {
                target.update(cx, |cockpit, cx| cockpit.stop_dev(session, cx));
            }),
    }
}
