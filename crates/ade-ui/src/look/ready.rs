use std::sync::LazyLock;

use ade_core::LookChoice;
use ade_words as say;
use gpui_kit::{App, WindowAppearance};

use super::own::file_of;
use super::shelf::Shelf;
use super::{Look, accent, as_read, font, native, usual, wear_as};
use crate::offscreen;

const BLACK: &str = "black";
const LIGHT: &str = "light";

const OTHERS: [&str; 5] = [
    include_str!("ready/graphite.toml"),
    include_str!("ready/contrast.toml"),
    include_str!("ready/light.toml"),
    include_str!("ready/kiiz.toml"),
    include_str!("ready/dala.toml"),
];

static READY: LazyLock<Vec<Look>> = LazyLock::new(|| {
    let others = OTHERS.iter().filter_map(|text| Look::read(text, None).ok());
    std::iter::once(usual().clone()).chain(others).collect()
});

pub fn ready() -> &'static [Look] {
    &READY
}

pub fn named(id: &str) -> Option<&'static Look> {
    ready().iter().find(|look| look.id == id)
}

pub fn name_of(id: &str) -> &'static str {
    match id {
        "graphite" => say::settings::graphite(),
        "contrast" => say::settings::high_contrast(),
        "light" => say::settings::light(),
        "kiiz" => say::settings::kiiz(),
        "dala" => say::settings::dala(),
        _ => say::settings::black(),
    }
}

pub fn wanted(choice: &LookChoice, is_night: bool) -> (Option<&str>, &'static str) {
    let (wanted, otherwise) = match (choice.follows_system, is_night) {
        (false, _) => (&choice.theme, BLACK),
        (true, true) => (&choice.by_night, BLACK),
        (true, false) => (&choice.by_day, LIGHT),
    };
    (wanted.as_deref(), otherwise)
}

pub fn chosen(choice: &LookChoice, is_night: bool) -> &'static Look {
    let (wanted, otherwise) = wanted(choice, is_night);
    let wanted = wanted.and_then(named);
    wanted.or_else(|| named(otherwise)).unwrap_or_else(usual)
}

pub fn follow(choice: &LookChoice, cx: &mut App) {
    if let Some(pretended) = offscreen::pretended_look() {
        let from_a_file = offscreen::pretended_theme();
        let look = from_a_file.or_else(|| named(&pretended));
        let look = look.unwrap_or_else(usual);
        return put_on(&with_what_was_chosen(look, choice, cx), cx);
    }
    if choice.follows_system {
        dress_the_app(None, cx);
    }
    let is_night = native::is_night(cx);
    let own = wanted(choice, is_night)
        .0
        .filter(|id| file_of(id).is_some());
    let kept = own.and_then(|id| Some(cx.try_global::<Shelf>()?.own(id)?.look.clone()));
    let look = match kept {
        Some(kept) => kept,
        None if own.is_some() && cx.has_global::<Look>() => return,
        None => chosen(choice, is_night).clone(),
    };
    let look = &look;
    if !choice.follows_system {
        dress_the_app(Some(look.is_dark), cx);
    }
    put_on(&with_what_was_chosen(look, choice, cx), cx);
}

fn with_what_was_chosen(look: &Look, choice: &LookChoice, cx: &App) -> Look {
    let dyed = accent::with(look, choice.accent.as_deref());
    font::with(dyed, choice.font.as_deref(), cx)
}

fn dress_the_app(is_dark: Option<bool>, cx: &App) {
    if offscreen::is_driven() {
        return;
    }
    cx.set_window_appearance(is_dark.map(|is_dark| match is_dark {
        true => WindowAppearance::Dark,
        false => WindowAppearance::Light,
    }));
}

fn put_on(look: &Look, cx: &mut App) {
    let is_worn = |worn: &Look| worn.id == look.id && worn.is_like(look);
    if cx.has_global::<Look>() && is_worn(as_read(cx)) {
        return;
    }
    wear_as(look, cx);
    cx.refresh_windows();
}
