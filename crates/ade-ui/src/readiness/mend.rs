use ade_bridge::readiness::{Readiness, Step};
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
use crate::words::Words as _;

const RUNS: &str = "Runs in a terminal inside Usta:";
const COPY: &str = "Copy the command";
const CONSOLE: &str = "With an Anthropic Console account";

pub(crate) fn command(told: &Told, readiness: &Readiness, cx: &App) -> Option<Div> {
    let line = SharedString::from(told.step?.line(readiness));
    let quiet = cx.theme().muted_foreground;
    let copy = Clipboard::new(ids::MEND_COPY)
        .value(line.clone())
        .tooltip(COPY)
        .accessibility_label(COPY);
    Some(
        h_flex()
            .flex_wrap()
            .gap_x(space::S2)
            .text_color(quiet)
            .child(div().type_meta().child(RUNS))
            .child(
                h_flex()
                    .min_w_0()
                    .gap(space::S1)
                    .child(mono(line, cx).min_w_0().text_size(face::NOTE))
                    .child(copy),
            ),
    )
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
    let ink = cx.theme().muted_foreground;
    let button = taking(id, step, cockpit, cx)
        .tooltip(CONSOLE)
        .tooltip_placement(Placement::Right);
    Some(button.word(ink, cx))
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
