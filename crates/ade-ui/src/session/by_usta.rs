use ade_core::TraceEvent;
use ade_forge::asks::was_sent_to_mend;
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Hsla, SharedString, div};

use super::SessionView;
use crate::cockpit::Cockpit;
use crate::forge::in_short;
use crate::ids;
use crate::tokens::{Type, space};
use crate::words::Words as _;

pub(super) fn ink_of_the_rule(text: &str, cx: &App) -> Hsla {
    match was_sent_to_mend(text) {
        Some(_) => cx.theme().border,
        None => cx.theme().input,
    }
}

fn may_be_stopped(view: &SessionView, event: &TraceEvent, cx: &App) -> bool {
    let session = event.session_id;
    let mending = view.cockpit.read(cx).mending_of(session);
    let goes = mending.is_some_and(|mending| in_short(mending).is_some());
    goes && view.asked_at(session, cx) == Some(event.started_at)
}

pub(super) fn signed(
    view: &SessionView,
    event: &TraceEvent,
    text: &str,
    cx: &Context<SessionView>,
) -> Option<impl IntoElement + use<>> {
    let told = SharedString::from(say::pr::sent_by_usta(was_sent_to_mend(text)?));
    let session = event.session_id;
    let quiet = cx.theme().muted_foreground;
    let stops = may_be_stopped(view, event, cx).then(|| {
        Button::new(ids::prompt_stops(event.id))
            .label(say::pr::stop_fixing())
            .word(quiet, cx)
            .on_click(cx.listener(move |view, _, _, cx| {
                let stops = |cockpit: &mut Cockpit, _: &mut Context<Cockpit>| {
                    cockpit.stops_mending(session);
                };
                view.cockpit.update(cx, stops);
            }))
    });
    let row = h_flex()
        .pt(space::S1)
        .gap(space::S3)
        .type_note()
        .text_color(quiet)
        .child(div().child(told.clone()).test_text(told))
        .children(stops);
    Some(row)
}
