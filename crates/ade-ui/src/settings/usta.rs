use ade_core::{Prefs, journal};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, SharedString, Window, div};

use super::chapters::Chapter;
use super::isle::Isle;
use super::line::{Control, Line};
use super::{counted, history, switch};
use crate::cockpit::Cockpit;
use crate::page::Aside;
use crate::tokens::{press, space};
use crate::words::Words as _;
use crate::{about, ids, release, tips};

pub(super) fn usta(
    cockpit: &Entity<Cockpit>,
    chosen: &Prefs,
    window: &mut Window,
    cx: &mut App,
) -> Isle {
    let history = history::row(cockpit, window, cx);
    let version = SharedString::from(about::version(cx));
    let version = Control::says([version.clone()], div().child(version));
    let newer = release::setting(cockpit, cx);
    let (written, newer) = newer.unzip();
    let looks = h_flex().gap(space::S2).children(newer).child(switch(
        ids::SETTINGS_RELEASES,
        say::settings::new_versions(),
        chosen.look_for_releases,
        |prefs, on| prefs.look_for_releases = on,
    ));
    let mut rows = vec![
        Line::setting(say::settings::version, Aside::default(), version, cx),
        Line::setting(
            say::settings::look_for_new_versions,
            Aside::told(say::settings::asks_github()),
            Control::says(written, looks),
            cx,
        ),
    ];
    rows.extend(chosen.look_for_releases.then(|| {
        let itself = switch(
            ids::SETTINGS_UPDATES_ITSELF,
            say::settings::updates_itself(),
            chosen.updates_itself,
            |prefs, on| prefs.updates_itself = on,
        );
        Line::setting(
            say::settings::updates_itself,
            Aside::told(say::settings::installs_at_a_quit()),
            itself,
            cx,
        )
    }));
    rows.extend(history);
    rows.push(counted::row(chosen, cx));
    rows.extend((!chosen.hints.is_fresh()).then(|| {
        let again = Button::new(ids::SETTINGS_HINTS)
            .label(say::tips::show_again())
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .on_click(|_, _, cx| tips::show_again(cx));
        Line::setting(
            say::tips::hints,
            Aside::default(),
            Control::says([say::tips::show_again()], again),
            cx,
        )
    }));
    rows.extend(journal::folder().map(|folder| {
        let show = Button::new(ids::SETTINGS_LOG)
            .label(say::settings::show_log())
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .on_click(move |_, _, cx| cx.reveal_path(&folder.join(journal::FILE)));
        Line::setting(
            say::settings::log,
            Aside::told(say::settings::log_holds()),
            Control::says([say::settings::show_log()], show),
            cx,
        )
    }));
    rows.push(report(cockpit, cx));
    Isle::of(Chapter::Usta, rows)
}

fn report(cockpit: &Entity<Cockpit>, cx: &App) -> Line {
    let target = cockpit.clone();
    let report = Button::new(ids::SETTINGS_VERSION)
        .label(say::settings::report())
        .word(cx.theme().foreground, cx)
        .mr(-press::PAD)
        .on_click(move |_, window, cx| about::open(&target, window, cx));
    Line::setting(
        say::settings::problem_or_idea,
        Aside::default(),
        Control::says([say::settings::report()], report),
        cx,
    )
}
