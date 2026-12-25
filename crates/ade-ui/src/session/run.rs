use ade_core::SessionId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::{App, Entity};

use crate::cockpit::{Cockpit, RunState};
use crate::ids;

pub(crate) fn run_button(cockpit: &Entity<Cockpit>, session: SessionId, cx: &App) -> Button {
    let state = cockpit.read(cx).run_state(session, cx);
    let target = cockpit.clone();
    let button = Button::new(ids::SESSION_RUN).ghost();
    match state {
        RunState::NoCommand => button
            .icon(IconName::Play)
            .tooltip(say::session::set_dev_command())
            .on_click(move |_, _, cx| {
                target.update(cx, |cockpit, cx| cockpit.offer_run(session, cx));
            }),
        RunState::Unreviewed => button
            .icon(IconName::Play)
            .tooltip(say::session::review_dev_command())
            .on_click(move |_, _, cx| {
                target.update(cx, |cockpit, cx| cockpit.open_session_project(session, cx));
            }),
        RunState::Idle(command) => button
            .icon(IconName::Play)
            .tooltip(say::session::run_a_command(command))
            .on_click(move |_, window, cx| {
                target.update(cx, |cockpit, cx| {
                    cockpit.run_dev(session, window, cx);
                });
            }),
        RunState::Running(command) => button
            .icon(IconName::Square)
            .tooltip(say::session::stop_a_command(command))
            .on_click(move |_, _, cx| {
                target.update(cx, |cockpit, cx| cockpit.stop_dev(session, cx));
            }),
    }
}
