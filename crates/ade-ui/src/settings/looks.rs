use ade_core::{Density, LookChoice, Prefs};
use ade_words as say;
use gpui_kit::{App, Div, IntoElement};

use super::stepper::Stepper;
use super::switch;
use crate::choice::{Hang, Options, choice};
use crate::look::{self, Look, accent};
use crate::page::{self, Aside, Leaf};
use crate::{ids, prefs, tongue};

type Place = fn(&mut LookChoice) -> &mut Option<String>;

fn themes(
    id: &'static str,
    worn: &Look,
    all: Vec<&'static str>,
    place: Place,
    cx: &App,
) -> impl IntoElement {
    let known = look::named(&worn.id).map_or_else(|| look::usual().id.as_str(), |look| &look.id);
    choice(
        id,
        Hang::End,
        Options::known(known, &all, look::name_of),
        move |theme: &'static str, cx| {
            prefs::change(cx, |prefs| *place(&mut prefs.look) = Some(theme.to_owned()));
        },
        cx,
    )
}

fn accents(worn: Option<&str>, cx: &App) -> impl IntoElement {
    let ready = (0..accent::READY.len()).map(Some);
    let all: Vec<Option<usize>> = [None].into_iter().chain(ready).collect();
    choice(
        ids::SETTINGS_ACCENT,
        Hang::End,
        Options::known(accent::place_of(worn), &all, accent::name_of),
        |place, cx| {
            let ready = place.and_then(|place| accent::READY.get(place));
            prefs::change(cx, |prefs| {
                prefs.look.accent = ready.map(|accent| (*accent).to_owned());
            });
        },
        cx,
    )
}

fn name_of_density(density: Density) -> &'static str {
    match density {
        Density::Tight => say::settings::tight(),
        Density::Usual => say::settings::usual(),
        Density::Roomy => say::settings::roomy(),
    }
}

pub(super) fn look(leaf: Leaf, chosen: &Prefs, cx: &App) -> Div {
    let of_kind = |dark: bool| {
        let looks = look::ready()
            .iter()
            .filter(move |look| look.is_dark == dark);
        looks.map(|look| look.id.as_str()).collect::<Vec<_>>()
    };
    let choice = &chosen.look;
    let mut rows = Vec::new();
    if choice.follows_system {
        let day = look::chosen(choice, false);
        let night = look::chosen(choice, true);
        rows.push(page::setting(
            say::settings::by_day,
            Aside::default(),
            themes(
                ids::SETTINGS_BY_DAY,
                day,
                of_kind(false),
                |look| &mut look.by_day,
                cx,
            ),
            cx,
        ));
        rows.push(page::setting(
            say::settings::by_night,
            Aside::default(),
            themes(
                ids::SETTINGS_BY_NIGHT,
                night,
                of_kind(true),
                |look| &mut look.by_night,
                cx,
            ),
            cx,
        ));
    } else {
        let worn = look::chosen(choice, true);
        let all = look::ready().iter().map(|look| look.id.as_str()).collect();
        rows.push(page::setting(
            say::settings::theme,
            Aside::default(),
            themes(ids::SETTINGS_THEME, worn, all, |look| &mut look.theme, cx),
            cx,
        ));
    }
    rows.push(page::setting(
        say::settings::as_in_macos,
        Aside::told(say::settings::light_by_day()),
        switch(
            ids::SETTINGS_FOLLOWS_MACOS,
            say::settings::as_in_macos(),
            choice.follows_system,
            |prefs, on| prefs.look.follows_system = on,
        ),
        cx,
    ));
    rows.push(page::setting(
        say::settings::accent,
        Aside::told(say::settings::colour_of_the_agent()),
        accents(chosen.look.accent.as_deref(), cx),
        cx,
    ));
    rows.push(page::setting(
        say::settings::text_size,
        Aside::told(say::settings::text_grows()),
        Stepper::of_the_text(chosen.text_size).drawn(cx),
        cx,
    ));
    rows.push(page::setting(
        say::settings::density,
        Aside::told(say::settings::rows_and_the_air()),
        choice(
            ids::SETTINGS_DENSITY,
            Hang::End,
            Options::known(chosen.density, &Density::ALL, name_of_density),
            |density, cx| prefs::change(cx, |prefs| prefs.density = density),
            cx,
        ),
        cx,
    ));
    rows.push(page::setting(
        say::settings::language,
        Aside::told(say::settings::programs_speak_their_own()),
        choice(
            ids::SETTINGS_TONGUE,
            Hang::End,
            Options::known(chosen.tongue, &tongue::offered(), tongue::name_of),
            |tongue, cx| prefs::change(cx, |prefs| prefs.tongue = tongue),
            cx,
        ),
        cx,
    ));
    page::section(leaf, say::settings::look(), rows, cx)
}
