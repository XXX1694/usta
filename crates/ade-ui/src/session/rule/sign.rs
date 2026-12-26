use ade_core::{Ability, EventId, TraceEvent};
use ade_words as say;
use gpui_kit::Context;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, Sizable};
use gpui_kit::prelude::*;

use crate::closed::Part;
use crate::ids;
use crate::session::SessionView;
use crate::widgets::inline_icon;
use crate::words::Words as _;

fn button(message: EventId, cx: &Context<SessionView>) -> Button {
    let label = say::rule::make_it_a_rule();
    Button::new(ids::rule_sign(message))
        .xsmall()
        .icon(inline_icon(IconName::Scale))
        .word(cx.theme().muted_foreground, cx)
        .accessibility_label(label)
        .tooltip(label)
        .on_click(cx.listener(move |view, _, window, cx| {
            view.makes_a_rule_of_the_selected(message, window, cx);
        }))
}

pub(in crate::session) fn sign(
    view: &SessionView,
    event: &TraceEvent,
    is_led: bool,
    cx: &Context<SessionView>,
) -> Option<Button> {
    let is_kept = Part::Rules.is_open() && view.shown_can(Ability::KeepsRules, cx);
    let button = is_kept.then(|| button(event.id, cx))?;
    Some(match is_led {
        true => button.track_focus(&view.rules.sign),
        false => button.tab_stop(false),
    })
}
