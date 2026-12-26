use ade_core::SessionId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, TestSupportExt, div};

use super::Panel;
use crate::cockpit::{Cockpit, RunState};
use crate::ids;
use crate::tokens::space;
use crate::widgets::{dot, mono};
use crate::words::Words as _;

pub(super) struct RunControl {
    cockpit: Entity<Cockpit>,
    session: SessionId,
    state: RunState,
    setup: Option<String>,
    place: Option<String>,
}

impl RunControl {
    pub(super) fn of(panel: &Panel, session: SessionId, cx: &Context<Panel>) -> Self {
        let view = panel.cockpit.read(cx);
        Self {
            cockpit: panel.cockpit.clone(),
            session,
            state: view.run_state(session, cx),
            setup: view.setup_command(session).map(str::to_owned),
            place: view.place_of_the_page(session),
        }
    }

    pub(super) fn has_no_command(&self) -> bool {
        self.state == RunState::NoCommand
    }

    pub(super) fn is_running(&self) -> bool {
        matches!(self.state, RunState::Running(_))
    }

    pub(super) fn command(&self) -> Option<&str> {
        match &self.state {
            RunState::Idle(command) | RunState::Running(command) => Some(command),
            RunState::NoCommand | RunState::Unreviewed => None,
        }
    }

    pub(super) fn button(&self, cx: &App) -> AnyElement {
        let (cockpit, session) = (self.cockpit.clone(), self.session);
        let button = Button::new(ids::PREVIEW_RUN)
            .word(cx.theme().foreground, cx)
            .flex_none();
        match &self.state {
            RunState::NoCommand | RunState::Unreviewed => button
                .label(if self.state == RunState::NoCommand {
                    say::panel::set_dev_command()
                } else {
                    say::panel::review_command()
                })
                .on_click(move |_, _, cx| {
                    cockpit.update(cx, |cockpit, cx| cockpit.open_session_project(session, cx));
                }),
            RunState::Idle(command) => button
                .label(say::panel::run_it())
                .tooltip(command.clone())
                .on_click(move |_, window, cx| {
                    cockpit.update(cx, |cockpit, cx| {
                        cockpit.run_dev(session, window, cx);
                    });
                }),
            RunState::Running(_) => button.label(say::panel::stop()).on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.stop_dev(session, cx));
            }),
        }
        .into_any_element()
    }

    fn setup_button(&self, cx: &App) -> Option<Button> {
        let setup = self.setup.as_ref()?;
        let (cockpit, session) = (self.cockpit.clone(), self.session);
        Some(
            Button::new(ids::PREVIEW_SETUP)
                .ghost()
                .flex_none()
                .icon(IconName::Blocks)
                .text_color(cx.theme().muted_foreground)
                .tooltip(say::panel::run_setup(setup))
                .on_click(move |_, window, cx| {
                    cockpit.update(cx, |cockpit, cx| {
                        cockpit.run_setup(session, window, cx);
                    });
                }),
        )
    }
}

pub(super) fn strip_control(run: &RunControl, runs_below: bool, cx: &App) -> Option<AnyElement> {
    let theme = cx.theme();
    let setup = run.setup_button(cx);
    let command = run.command().filter(|_| !runs_below);
    let place = run.place.clone().filter(|_| command.is_some());
    if setup.is_none() && command.is_none() {
        return None;
    }
    Some(
        h_flex()
            .min_w_0()
            .gap(space::S2)
            .when(run.is_running(), |row| row.child(dot(theme.success)))
            .children(command.map(|command| {
                div().min_w_0().child(
                    mono(command.to_owned(), cx)
                        .truncate()
                        .text_color(theme.muted_foreground),
                )
            }))
            .children(place.map(|place| {
                mono(place, cx)
                    .id(ids::PREVIEW_PLACE)
                    .flex_none()
                    .text_color(theme.muted_foreground)
                    .test_support()
            }))
            .children(setup)
            .when(command.is_some(), |row| row.child(run.button(cx)))
            .into_any_element(),
    )
}
