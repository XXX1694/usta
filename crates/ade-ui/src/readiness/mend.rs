use ade_bridge::readiness::{Readiness, Step};
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, ElementId, Entity, SharedString, div};

use super::words::{self, Stands, Told};
use crate::cockpit::Cockpit;
use crate::fill;
use crate::tokens::{Type, radius, space};
use crate::widgets::mono;
use crate::words::Words as _;

pub(crate) fn command(told: &Told, readiness: &Readiness, cx: &App) -> Option<Div> {
    let step = told.step?;
    let line = mono(SharedString::from(step.line(readiness)), cx).text_color(fill::soft(cx));
    let inset = div()
        .w_full()
        .px(space::S3)
        .py(space::S2)
        .rounded(radius::LG)
        .bg(fill::inset(cx))
        .child(line);
    let caption = div()
        .type_note()
        .text_color(fill::idle(cx))
        .child(words::caption(step));
    Some(v_flex().w_full().gap(space::S1).child(inset).child(caption))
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
    let line = step.line(cockpit.read(cx).readiness());
    let ink = cx.theme().muted_foreground;
    Some(taking(id, step, cockpit, cx).tooltip(line).word(ink, cx))
}

pub(crate) fn in_the_way(readiness: &Readiness) -> Option<Told> {
    [words::claude(readiness), words::account(readiness)]
        .into_iter()
        .find(|told| {
            told.stands == Stands::Missing
                || (told.stands == Stands::Looking && told.note.is_some())
        })
}

pub(crate) fn explained(told: &Told, readiness: &Readiness, cx: &App) -> Div {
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
        .children(command(told, readiness, cx).map(|command| div().pt(space::S2).child(command)))
}
