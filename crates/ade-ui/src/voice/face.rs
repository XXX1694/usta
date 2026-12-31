use ade_voice::Lang;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::Escape;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, KeyDownEvent, Role, SharedString, TestSupportExt, Window, div};

use super::spot::{Part, Spot};
use super::{Phase, is_cancelled, is_pressed, shared};
use crate::shortcuts::Dictate;
use crate::tokens::{Type, space};
use crate::words::Words as _;

const KEY: &str = "f4";

#[derive(Clone, Copy, Default)]
struct Stands {
    phase: Phase,
    percent: u8,
    lang: Option<Lang>,
    fetches: Option<(Lang, u8)>,
}

pub(crate) fn key_down(spot: &Spot, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
    if event.keystroke.key != KEY || event.keystroke.modifiers.modified() {
        return;
    }
    if !event.is_held {
        is_pressed(spot, window, cx);
    }
    cx.stop_propagation();
}

pub(crate) fn is_left_by_escape(spot: &Spot, window: &mut Window, cx: &mut App) -> bool {
    let stands = now_at(spot, cx);
    let is_on = stands.phase.is_at_work() || stands.phase == Phase::Downloading;
    if is_on {
        match stands.phase == Phase::Downloading || stands.fetches.is_some() {
            true => is_cancelled(window, cx),
            false => super::is_ended(window, cx),
        }
    }
    is_on
}

fn named(lang: Lang) -> &'static str {
    match lang {
        Lang::English => say::voice::english(),
        Lang::Russian => say::voice::russian(),
        Lang::Kazakh => say::voice::kazakh(),
    }
}

impl Stands {
    fn told(self) -> Option<String> {
        if let Some((lang, percent)) = self.fetches {
            return Some(say::voice::downloading_a_language(named(lang), percent));
        }
        match (self.phase, self.lang) {
            (Phase::Idle, _) => None,
            (Phase::Downloading, _) => Some(say::voice::downloading(self.percent)),
            (Phase::Opening, _) => Some(say::voice::opening().to_owned()),
            (Phase::Listening, Some(lang)) => Some(say::voice::listening_in(named(lang))),
            (Phase::Listening, None) => Some(say::voice::listening().to_owned()),
            (Phase::Working, _) => Some(say::voice::working().to_owned()),
            (Phase::Reason(reason), _) => Some(reason.words().to_owned()),
        }
    }

    fn may_be_called_off(self) -> bool {
        self.phase == Phase::Downloading || self.fetches.is_some()
    }
}

fn now_at(spot: &Spot, cx: &App) -> Stands {
    let Some(voice) = shared(cx) else {
        return Stands::default();
    };
    let voice = voice.read(cx);
    if !voice.is_at(spot.place()) {
        return Stands::default();
    }
    Stands {
        phase: voice.phase,
        percent: voice.percent(),
        lang: voice.lang.filter(|_| voice.is_known),
        fetches: voice.fetches,
    }
}

pub(crate) fn mic(spot: &Spot, cx: &App) -> AnyElement {
    let is_on = now_at(spot, cx).phase.is_at_work();
    let (ink, told) = match is_on {
        true => (cx.theme().ring, say::voice::finish()),
        false => (cx.theme().muted_foreground, say::voice::dictate()),
    };
    let pressed = spot.clone();
    div()
        .id(spot.part(Part::Mic))
        .flex_none()
        .aria_label(told)
        .child(
            Button::new(spot.part(Part::Mark))
                .icon(IconName::Mic)
                .word(ink, cx)
                .tab_stop(spot.is_the_composer())
                .tooltip_with_action(told, &Dictate, None)
                .on_click(move |_, window, cx| is_pressed(&pressed, window, cx)),
        )
        .test_support()
        .into_any_element()
}

pub(crate) fn said_at(spot: &Spot, cx: &App) -> Option<String> {
    now_at(spot, cx).told()
}

pub(crate) fn strip(spot: &Spot, cx: &App) -> Option<AnyElement> {
    drawn(spot, true, cx)
}

fn drawn(spot: &Spot, is_whole: bool, cx: &App) -> Option<AnyElement> {
    let stands = now_at(spot, cx);
    let words = SharedString::from(stands.told()?);
    let quiet = cx.theme().muted_foreground;
    let stops = stands.may_be_called_off().then(|| {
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
        let (pressed, left) = (spot.clone(), spot.clone());
        self.on_key_down(move |event, window, cx| key_down(&spot, event, window, cx))
            .on_action(move |_: &Dictate, window, cx| is_pressed(&pressed, window, cx))
            .capture_action(move |_: &Escape, window, cx| {
                if is_left_by_escape(&left, window, cx) {
                    cx.stop_propagation();
                }
            })
    }
}

impl<T: InteractiveElement + ParentElement> Spoken for T {}
