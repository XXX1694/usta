use ade_core::{Ability, EventId, TraceEvent};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context};

use crate::closed::Part;
use crate::ids;
use crate::session::SessionView;
use crate::tokens::{size, space};
use crate::widgets::{ROW_GROUP, inline_icon};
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
) -> Option<AnyElement> {
    let is_kept = Part::Rules.is_open() && view.shown_can(Ability::KeepsRules, cx);
    if view.is_behind() || !is_kept {
        return None;
    }
    let button = button(event.id, cx);
    let button = match is_led {
        true => button.track_focus(&view.rules.sign),
        false => button.tab_stop(false),
    };
    let sign = h_flex()
        .absolute()
        .top_0()
        .left_full()
        .pl(space::S0_5)
        .h(size::CHAPTER_LINE)
        .when(!is_led, |sign| sign.invisible())
        .group_hover(ROW_GROUP, |sign| sign.visible())
        .child(button);
    Some(sign.into_any_element())
}
