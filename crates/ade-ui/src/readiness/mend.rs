use ade_bridge::readiness::{Readiness, Step};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::{ActiveTheme, Placement, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, ElementId, Entity, SharedString, div};

use super::words::{self, Stands, Told};
use crate::cockpit::Cockpit;
use crate::ids;
use crate::tokens::{Type, face, space};
use crate::widgets::mono;

fn does(step: Step) -> &'static str {
    match step {
        Step::Install => say::readiness::downloads_claude_code(),
        Step::Update => say::readiness::brings_claude_code_up_to_date(),
        Step::SignIn | Step::SignInToConsole => say::readiness::the_browser_signs_you_in(),
    }
}

pub(crate) fn command(told: &Told, readiness: &Readiness, cx: &App) -> Option<Div> {
    let step = told.step?;
    let said = div()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(does(step));
    let line = to_copy(step.line(readiness).into(), cx);
    Some(v_flex().items_center().child(said).child(line))
}

pub(crate) fn to_copy(line: SharedString, cx: &App) -> Div {
    let copy = Clipboard::new(ids::MEND_COPY)
        .value(line.clone())
        .tooltip(say::readiness::copy_command())
        .accessibility_label(say::readiness::copy_command());
    h_flex()
        .min_w_0()
        .gap(space::S1)
        .text_color(cx.theme().muted_foreground)
        .child(mono(line, cx).min_w_0().text_size(face::NOTE))
        .child(copy)
}

pub(crate) fn shown(line: SharedString, cx: &App) -> Div {
    h_flex()
        .flex_wrap()
        .gap_x(space::S2)
        .text_color(cx.theme().muted_foreground)
        .child(
            div()
                .type_meta()
                .child(say::readiness::runs_in_terminal_inside()),
        )
        .child(to_copy(line, cx))
}

fn taking(id: impl Into<ElementId>, step: Step, cockpit: &Entity<Cockpit>, cx: &App) -> Button {
    let label = words::label(step, cockpit.read(cx).readiness());
    let cockpit = cockpit.clone();
    Button::new(id).label(label).on_click(move |_, window, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.take_step(step, window, cx));
    })
}

pub(crate) fn act(
    id: impl Into<ElementId>,
    told: &Told,
    cockpit: &Entity<Cockpit>,
    cx: &App,
) -> Option<Button> {
    Some(taking(id, told.step?, cockpit, cx))
}

pub(crate) fn other_way(
    id: impl Into<ElementId>,
    told: &Told,
    cockpit: &Entity<Cockpit>,
    cx: &App,
) -> Option<Button> {
    let step = match told.step? {
        Step::SignIn => Step::SignInToConsole,
        _ => return None,
    };
    let button = taking(id, step, cockpit, cx)
        .tooltip(say::readiness::with_anthropic_console_account())
        .tooltip_placement(Placement::Bottom);
    Some(button)
}

pub(crate) fn in_the_way(readiness: &Readiness) -> Option<Told> {
    [words::claude(readiness), words::account(readiness)]
        .into_iter()
        .find(|told| {
            told.stands == Stands::Missing
                || (told.stands == Stands::Looking && told.note.is_some())
        })
}

pub(crate) fn explained(told: &Told, cx: &App) -> Div {
    let note = told.note.clone().map(|note| {
        div()
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child(note)
    });
    v_flex()
        .w_full()
        .child(div().type_body().font_medium().child(told.title.clone()))
        .children(note)
}
