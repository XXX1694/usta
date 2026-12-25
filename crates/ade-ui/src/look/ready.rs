use std::sync::LazyLock;

use ade_core::LookChoice;
use ade_words as say;
use gpui_kit::{App, WindowAppearance};

use super::{ActiveLook as _, Look, native, usual, wear_as};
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

pub fn chosen(choice: &LookChoice, is_night: bool) -> &'static Look {
    let (wanted, otherwise) = match (choice.follows_system, is_night) {
        (false, _) => (&choice.theme, BLACK),
        (true, true) => (&choice.by_night, BLACK),
        (true, false) => (&choice.by_day, LIGHT),
    };
    let wanted = wanted.as_deref().and_then(named);
    wanted.or_else(|| named(otherwise)).unwrap_or_else(usual)
}

pub fn follow(choice: &LookChoice, cx: &mut App) {
    if let Some(pretended) = offscreen::pretended_look() {
        return put_on(named(&pretended).unwrap_or_else(usual), cx);
    }
    native::follows_macos(choice.follows_system);
    let is_night = matches!(
        cx.window_appearance(),
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    );
    let look = chosen(choice, is_night);
    if !choice.follows_system {
        native::is_always(look.is_dark);
    }
    put_on(look, cx);
}

fn put_on(look: &'static Look, cx: &mut App) {
    if cx.has_global::<Look>() && cx.look().id == look.id {
        return;
    }
    wear_as(look, cx);
    cx.refresh_windows();
}
