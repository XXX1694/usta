use ade_core::LookChoice;
use ade_words as say;
use gpui_kit::{App, Div, SharedString, Stateful};

use crate::choice::{Hang, Options, choice};
use crate::look::ActiveLook as _;
use crate::look::font::{lost, name_of, offered};
use crate::look::shelf::Shelf;
use crate::page::{self, Aside};
use crate::{ids, prefs};

fn of_the_theme(cx: &App) -> Option<&str> {
    let own = cx.try_global::<Shelf>()?.own(&cx.look().id)?;
    own.look.fonts.words.as_deref()
}

fn names(chosen: Option<&str>, cx: &App) -> Vec<Option<String>> {
    let offered = offered(cx);
    let foreign = chosen.filter(|chosen| !offered.contains(chosen));
    let all = offered.iter().copied().chain(foreign);
    let all = all.map(|name| Some(name.to_owned()));
    [None].into_iter().chain(all).collect()
}

fn label(name: Option<&str>, of_the_theme: Option<&str>) -> String {
    match (name, of_the_theme) {
        (Some(name), _) => name_of(name).to_owned(),
        (None, Some(font)) => say::settings::as_in_the_theme_with(name_of(font)),
        (None, None) => say::settings::as_in_the_theme().to_owned(),
    }
}

pub(super) fn row(wished: &LookChoice, cx: &App) -> Stateful<Div> {
    let chosen = wished.font.as_deref();
    let theirs = of_the_theme(cx);
    let names = names(chosen, cx);
    let worn = names.iter().position(|name| name.as_deref() == chosen);
    let all: Vec<usize> = (0..names.len()).collect();
    let options = Options::named(worn.unwrap_or_default(), &all, |at| {
        label(names[at].as_deref(), theirs)
    });
    let missing = lost(chosen.or(theirs), cx.look());
    let aside = Aside {
        regret: missing
            .map(say::themes::system_font_stands_in)
            .map(SharedString::from),
        told: Some(say::settings::words_of_the_window().into()),
    };
    let control = choice(
        ids::SETTINGS_FONT,
        Hang::End,
        options,
        move |at: usize, cx| {
            if let Some(name) = names.get(at) {
                prefs::change(cx, |prefs| prefs.look.font.clone_from(name));
            }
        },
        cx,
    );
    page::setting(say::settings::font, aside, control, cx)
}
