use ade_words::{self as say, Tongue};
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::set_locale;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Global, Window};

use crate::offscreen;
use crate::shortcuts;
use crate::toasts;

#[derive(Clone, Copy, Default)]
struct OfMacOs(Option<Tongue>);

impl Global for OfMacOs {}

pub struct Spoken;

impl Global for Spoken {}

pub fn learn_from_macos(cx: &mut App) {
    cx.set_global(OfMacOs(preferred()));
}

pub fn follow(chosen: Option<Tongue>, cx: &mut App) {
    if let Some(pretended) = offscreen::pretended_tongue() {
        return speak(pretended, cx);
    }
    let known = cx.try_global::<OfMacOs>().and_then(|of| of.0);
    let chosen = chosen.filter(|tongue| tongue.is_ready()).or(known);
    speak(chosen.unwrap_or_default(), cx);
}

pub fn speak(tongue: Tongue, cx: &mut App) {
    if say::tongue() == tongue {
        return;
    }
    say::speak(tongue);
    set_locale(tongue.code());
    cx.set_menus(shortcuts::menus());
    toasts::clear(cx);
    cx.set_global(Spoken);
    cx.refresh_windows();
}

pub fn of_the_person(chosen: Option<Tongue>) -> Tongue {
    let chosen = chosen.filter(|tongue| tongue.is_ready()).or_else(preferred);
    chosen.unwrap_or_default()
}

pub fn offered() -> Vec<Option<Tongue>> {
    let ready = Tongue::ALL.into_iter().filter(|tongue| tongue.is_ready());
    [None].into_iter().chain(ready.map(Some)).collect()
}

pub fn name_of(tongue: Option<Tongue>) -> &'static str {
    tongue.map_or_else(say::settings::as_in_macos, Tongue::own_name)
}

pub(crate) fn field(
    hint: fn() -> &'static str,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    cx.new(|cx: &mut Context<InputState>| {
        cx.observe_global_in::<Spoken>(window, move |field, window, cx| {
            field.set_placeholder(hint(), window, cx);
        })
        .detach();
        InputState::new(window, cx).placeholder(hint())
    })
}

pub(crate) fn growing_field(
    hint: fn() -> &'static str,
    most_lines: usize,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TextareaState> {
    cx.new(|cx: &mut Context<TextareaState>| {
        cx.observe_global_in::<Spoken>(window, move |field, window, cx| {
            field.set_placeholder(hint(), window, cx);
        })
        .detach();
        answering(most_lines, window, cx).placeholder(hint())
    })
}

pub(crate) fn answering(
    most_lines: usize,
    window: &mut Window,
    cx: &mut Context<TextareaState>,
) -> TextareaState {
    let field = TextareaState::new(window, cx).auto_grow(1, most_lines);
    field.submit_on_enter(true)
}

#[cfg(target_os = "macos")]
fn preferred() -> Option<Tongue> {
    let asked = objc2_foundation::NSLocale::preferredLanguages();
    first_known(asked.iter().map(|code| code.to_string()))
}

#[cfg(not(target_os = "macos"))]
fn preferred() -> Option<Tongue> {
    first_known(std::env::var("LANG").ok())
}

fn first_known(codes: impl IntoIterator<Item = String>) -> Option<Tongue> {
    let mut known = codes.into_iter().filter_map(|code| Tongue::of_code(&code));
    known.find(|tongue| tongue.is_ready())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(codes: &[&str]) -> Option<Tongue> {
        first_known(codes.iter().map(|code| (*code).to_owned()))
    }

    #[test]
    fn the_first_tongue_of_macos_that_is_ready_is_taken() {
        assert_eq!(first(&["en-KZ", "kk-KZ", "ru-KZ"]), Some(Tongue::English));
        assert_eq!(first(&["de-DE", "ru-RU", "en-US"]), Some(Tongue::Russian));
        assert_eq!(first(&["ja-JP"]), None);
        assert_eq!(first(&["kk-KZ", "ru-KZ"]), Some(Tongue::Kazakh));
    }
}
