use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, KeyDownEvent, KeyUpEvent, Keystroke, MouseButton, Role, SharedString,
    TestSupportExt, Window, div,
};

use super::spot::{Part, Spot};
use super::{Phase, begins, ends, is_cancelled, shared};
use crate::tokens::{Type, space};
use crate::words::Words as _;

const KEY: &str = "f4";

pub(crate) fn is_the_key(key: &Keystroke) -> bool {
    key.key == KEY
}

pub(crate) fn key_down(spot: &Spot, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
    if !is_the_key(&event.keystroke) || event.keystroke.modifiers.modified() {
        return;
    }
    if !event.is_held {
        begins(spot, window, cx);
    }
    cx.stop_propagation();
}

fn told(phase: Phase, percent: u8) -> Option<String> {
    match phase {
        Phase::Idle => None,
        Phase::Downloading => Some(say::voice::downloading(percent)),
        Phase::Opening | Phase::Listening => Some(say::voice::listening().to_owned()),
        Phase::Working => Some(say::voice::working().to_owned()),
        Phase::Reason(reason) => Some(reason.words().to_owned()),
    }
}

fn now_at(spot: &Spot, cx: &App) -> (Phase, u8) {
    let Some(voice) = shared(cx) else {
        return (Phase::Idle, 0);
    };
    let voice = voice.read(cx);
    (voice.phase_at(spot.place()), voice.percent())
}

pub(crate) fn mic(spot: &Spot, cx: &App) -> AnyElement {
    let (phase, percent) = now_at(spot, cx);
    let ink = match phase.is_at_work() {
        true => cx.theme().ring,
        false => cx.theme().muted_foreground,
    };
    let tip = told(phase, percent).unwrap_or_else(|| say::voice::mic_also().to_owned());
    let pressed = spot.clone();
    div()
        .id(spot.part(Part::Mic))
        .flex_none()
        .aria_label(say::voice::mic())
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            begins(&pressed, window, cx);
        })
        .on_mouse_up(MouseButton::Left, |_, window, cx| ends(window, cx))
        .on_mouse_up_out(MouseButton::Left, |_, window, cx| ends(window, cx))
        .child(
            Button::new(spot.part(Part::Mark))
                .icon(IconName::Mic)
                .word(ink, cx)
                .tab_stop(spot.is_the_composer())
                .tooltip(tip),
        )
        .test_support()
        .into_any_element()
}

pub(crate) fn said_at(spot: &Spot, cx: &App) -> Option<String> {
    let (phase, percent) = now_at(spot, cx);
    told(phase, percent)
}

pub(crate) fn strip(spot: &Spot, cx: &App) -> Option<AnyElement> {
    drawn(spot, true, cx)
}

fn drawn(spot: &Spot, is_whole: bool, cx: &App) -> Option<AnyElement> {
    let (phase, percent) = now_at(spot, cx);
    let words = SharedString::from(told(phase, percent)?);
    let quiet = cx.theme().muted_foreground;
    let stops = (phase == Phase::Downloading).then(|| {
        Button::new(spot.part(Part::Cancel))
            .label(say::voice::cancel_download())
            .word(quiet, cx)
            .on_click(|_, window, cx| is_cancelled(window, cx))
    });
    let strip = h_flex()
        .id(spot.part(Part::Strip))
        .map(|strip| match is_whole {
            true => strip.w_full(),
            false => strip.flex_none(),
        })
        .gap(space::S2)
        .px(space::S1)
        .role(Role::Status)
        .aria_label(words.clone())
        .child(
            div()
                .when(is_whole, |words| words.flex_1().min_w_0())
                .truncate()
                .type_meta()
                .text_color(quiet)
                .child(words),
        )
        .children(stops)
        .test_support();
    Some(strip.into_any_element())
}

pub(crate) trait Spoken: InteractiveElement + ParentElement + Sized {
    fn spoken(self, spot: Spot, cx: &App) -> Self {
        let told = strip(&spot, cx);
        self.hears_into(spot).children(told)
    }

    fn spoken_in_a_line(self, spot: Spot, cx: &App) -> Self {
        let told = drawn(&spot, false, cx);
        self.hears_into(spot).children(told)
    }

    fn hears_into(self, spot: Spot) -> Self {
        self.on_key_down(move |event, window, cx| key_down(&spot, event, window, cx))
            .capture_key_up(|event: &KeyUpEvent, window, cx| {
                if is_the_key(&event.keystroke) {
                    ends(window, cx);
                }
            })
    }
}

impl<T: InteractiveElement + ParentElement> Spoken for T {}
