use ade_core::{Density, Glass, Prefs};
use ade_words as say;
use gpui_kit::{App, IntoElement};

use super::chapters::Chapter;
use super::isle::Isle;
use super::line::Line;
use super::stepper::Stepper;
use super::{fonts, switch, themes};
use crate::choice::{Hang, Options, choice};
use crate::look::{ActiveLook as _, accent};
use crate::page::Aside;
use crate::{ids, prefs, tongue};

fn accents(worn: Option<&str>, cx: &App) -> impl IntoElement {
    let ready = (0..accent::READY.len()).map(Some);
    let all: Vec<Option<usize>> = [None].into_iter().chain(ready).collect();
    let shades = all.iter().map(|place| accent::sample(*place, cx.look()));
    let shades: Vec<_> = all.iter().copied().zip(shades).collect();
    let shade_of = move |place: Option<usize>| {
        let found = shades.iter().find(|(known, _)| *known == place);
        found.and_then(|(_, shade)| *shade)
    };
    choice(
        ids::SETTINGS_ACCENT,
        Hang::End,
        Options::known(accent::place_of(worn), &all, accent::name_of).dotted(shade_of),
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

fn name_of_glass(glass: Glass) -> &'static str {
    match glass {
        Glass::Clear => say::settings::glass_clear(),
        Glass::Tinted => say::settings::glass_tinted(),
        Glass::Off => say::settings::glass_off(),
    }
}

pub(super) fn look(chosen: &Prefs, cx: &App) -> Isle {
    let wished = &chosen.look;
    let follows = switch(
        ids::SETTINGS_FOLLOWS_MACOS,
        say::settings::theme_as_in_macos(),
        wished.follows_system,
        |prefs, on| prefs.look.follows_system = on,
    );
    let mut rows = vec![Line::setting(
        say::settings::theme_as_in_macos,
        Aside::default(),
        follows,
        cx,
    )];
    rows.extend(themes::rows(wished, cx));
    rows.push(Line::setting(
        say::settings::accent,
        Aside::told(say::settings::colour_of_the_agent()),
        accents(chosen.look.accent.as_deref(), cx),
        cx,
    ));
    rows.push(Line::setting(
        say::settings::glass,
        Aside::told(say::settings::desktop_through_the_window()),
        choice(
            ids::SETTINGS_GLASS,
            Hang::End,
            Options::known(chosen.glass, &Glass::ALL, name_of_glass),
            |glass, cx| prefs::change(cx, |prefs| prefs.glass = glass),
            cx,
        ),
        cx,
    ));
    rows.push(fonts::row(wished, cx));
    rows.push(Line::setting(
        say::settings::text_size,
        Aside::told(say::settings::text_grows()),
        Stepper::of_the_text(chosen.text_size).drawn(cx),
        cx,
    ));
    rows.push(Line::setting(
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
    rows.push(Line::setting(
        say::settings::status_bar,
        Aside::told(say::settings::what_the_bar_says()),
        switch(
            ids::SETTINGS_BAR,
            say::settings::status_bar(),
            chosen.status_bar,
            |prefs, on| prefs.status_bar = on,
        ),
        cx,
    ));
    rows.push(Line::setting(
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
    Isle::of(Chapter::Look, rows)
}
