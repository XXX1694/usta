use ade_core::{LID_GUARDS, LidGuard, Prefs};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::popover::Popover;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, App, IntoElement, Role, ScrollHandle, SharedString, TestSupportExt, Window, div,
};

use super::line::{Control, Line};
use super::switch;
use crate::commits::cut_below;
use crate::ids;
use crate::page::Aside;
use crate::tokens::{Type, size, space, width};
use crate::words::Words as _;

fn gives_back(guard: LidGuard) -> &'static str {
    match guard {
        LidGuard::Display => say::settings::lid_back_with_a_display(),
        LidGuard::Power => say::settings::lid_back_on_battery(),
        LidGuard::Heat => say::settings::lid_back_when_hot(),
    }
}

pub fn what_the_lid_does() -> String {
    let guards = LID_GUARDS.into_iter().map(gives_back);
    let all: Vec<&str> = guards.chain([say::settings::lid_back_at_rest()]).collect();
    say::settings::lid_closed_does(all.join(", "))
}

fn all_of_it(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let scroll = window.use_keyed_state(ids::SETTINGS_LID_GOES_ON, cx, |_, _| ScrollHandle::new());
    let scroll = scroll.read(cx).clone();
    let room = window.viewport_size().height - size::AROUND_LID.px();
    let goes_on = -scroll.offset().y < scroll.max_offset().y - space::S1;
    let told = [
        SharedString::from(what_the_lid_does()),
        say::settings::lid_closed_told().into(),
    ];
    let spoken = format!("{} {}", told[0], told[1]);
    let words = v_flex()
        .id(ids::SETTINGS_LID_TOLD)
        .role(Role::Group)
        .aria_label(SharedString::from(spoken))
        .w(width::POPOVER)
        .max_h(room.max(size::ASKED_LEAST.px()))
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .gap(space::S3)
        .type_meta()
        .text_color(cx.theme().foreground)
        .children(told.map(|part| div().flex_none().child(part)))
        .test_support();
    let cut = cut_below(cx).id(ids::SETTINGS_LID_GOES_ON).test_support();
    div()
        .relative()
        .child(words)
        .when(goes_on, |told| told.child(cut))
}

fn more(cx: &App) -> Popover {
    let button = Button::new(ids::SETTINGS_LID_MORE)
        .label(say::settings::lid_closed_more())
        .word(cx.theme().muted_foreground, cx);
    Popover::new(ids::SETTINGS_LID_POPOVER)
        .anchor(Anchor::TopRight)
        .offset(space::S2)
        .trigger(button)
        .content(|_, window, cx| all_of_it(window, cx))
}

pub(super) fn row(chosen: &Prefs, cx: &App) -> Line {
    let aside = Aside {
        regret: Some(say::settings::lid_closed_line().into()),
        told: None,
    };
    let switched = switch(
        ids::SETTINGS_LID_CLOSED,
        say::settings::lid_closed(),
        chosen.lid_closed,
        |prefs, on| prefs.lid_closed = on,
    );
    let control = h_flex().gap(space::S2).child(more(cx)).child(switched);
    Line::setting(
        say::settings::lid_closed,
        aside,
        Control::says([say::settings::lid_closed_more()], control),
        cx,
    )
}
