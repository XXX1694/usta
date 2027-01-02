use std::path::PathBuf;

use ade_core::LookChoice;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, PathPromptOptions, SharedString, Window};

use super::line::{Control, Line, choice};
use crate::choice::Options;
use crate::look::community::PAGE;
use crate::look::own::{Own, file_of};
use crate::look::shelf::{self, Shelf, why};
use crate::look::{self, ActiveLook as _};
use crate::page::Aside;
use crate::toasts::{self, Toast};
use crate::tokens::{press, space};
use crate::words::Words as _;
use crate::{demo, ids, prefs};

type Place = fn(&mut LookChoice) -> &mut Option<String>;
type Known = (String, SharedString);

fn known(is_wanted: impl Fn(bool) -> bool, cx: &App) -> Vec<Known> {
    let ready = look::ready().iter().filter(|look| is_wanted(look.is_dark));
    let ready = ready.map(|look| (look.id.clone(), SharedString::from(look::name_of(&look.id))));
    let own = cx.try_global::<Shelf>().into_iter().flat_map(Shelf::owns);
    let own = own.filter(|own| is_wanted(own.look.is_dark));
    let own = own.map(|own| (own.look.id.clone(), SharedString::from(own.name.clone())));
    ready.chain(own).collect()
}

fn list(
    id: &'static str,
    chosen: (Option<&str>, &str),
    known: Vec<Known>,
    place: Place,
    cx: &App,
) -> Control {
    let (wanted, otherwise) = chosen;
    let at = |id: &str| known.iter().position(|(known, _)| known == id);
    let worn = wanted.and_then(at).or_else(|| at(otherwise));
    let all: Vec<usize> = (0..known.len()).collect();
    let names: Vec<String> = known.iter().map(|(_, name)| name.to_string()).collect();
    let options = Options::named(worn.unwrap_or_default(), &all, |at| names[at].clone());
    choice(
        id,
        options,
        move |at: usize, cx| {
            let Some((id, _)) = known.get(at) else {
                return;
            };
            let density = cx
                .try_global::<Shelf>()
                .and_then(|shelf| shelf.own(id)?.density);
            prefs::change(cx, |prefs| {
                *place(&mut prefs.look) = Some(id.clone());
                prefs.density = density.unwrap_or(prefs.density);
            });
        },
        cx,
    )
}

fn lacks_a_font_of_code(own: &Own, cx: &App) -> Option<String> {
    let wanted = own.look.fonts.code.as_ref()?;
    let is_lost = cx.look().id == own.look.id && cx.look().fonts.code.is_none();
    is_lost.then(|| say::themes::no_such_font(wanted))
}

fn note_of(id: Option<&str>, cx: &App) -> Option<String> {
    let id = id.filter(|id| file_of(id).is_some())?;
    let shelf = cx.try_global::<Shelf>()?;
    let Some(kept) = shelf.kept(id) else {
        return Some(say::themes::last_look_stays(say::themes::is_gone()));
    };
    match &kept.own {
        Err(refused) => Some(say::themes::last_look_stays(why(refused))),
        Ok(own) if own.moved > 0 => Some(say::themes::colours_were_moved(own.moved)),
        Ok(own) if !own.not_known.is_empty() => {
            Some(say::themes::not_known_there(own.not_known.join(", ")))
        }
        Ok(own) => lacks_a_font_of_code(own, cx),
    }
}

fn setting_of(
    title: fn() -> &'static str,
    id: &'static str,
    chosen: (Option<&str>, &str),
    known: Vec<Known>,
    place: Place,
    cx: &App,
) -> Line {
    let aside = Aside {
        regret: note_of(chosen.0, cx).map(SharedString::from),
        told: None,
    };
    Line::setting(title, aside, list(id, chosen, known, place, cx), cx)
}

fn was_not(title: &'static str, message: String, window: &mut Window, cx: &mut App) {
    toasts::push(Toast::error(message).title(title).key(title), window, cx);
}

fn add(window: &mut Window, cx: &mut App) {
    if demo::refuses(window, cx) {
        return;
    }
    let chosen = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some(say::themes::add().into()),
    });
    let handle = window.window_handle();
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(paths))) = chosen.await else {
            return;
        };
        let Some(file) = paths.into_iter().next() else {
            return;
        };
        cx.update(|cx| {
            shelf::add(file, cx, move |done, cx| {
                let Err(refused) = done else {
                    return;
                };
                let told = handle.update(cx, |_, window, cx| {
                    was_not(say::themes::was_not_added(), why(&refused), window, cx);
                });
                if let Err(error) = told {
                    tracing::debug!(%error, "nobody is left to hear about a theme");
                }
            });
        });
    })
    .detach();
}

fn save(window: &mut Window, cx: &mut App) {
    let look = cx.look();
    let known = cx
        .try_global::<Shelf>()
        .and_then(|shelf| shelf.own(&look.id));
    let name = known.map_or_else(
        || look::name_of(&look.id).to_owned(),
        |own| own.name.clone(),
    );
    let text = look.written(&name, crate::tokens::scale::density());
    let folder = std::env::var_os("HOME").map_or_else(PathBuf::new, PathBuf::from);
    let file = format!("{name}.toml");
    let chosen = cx.prompt_for_new_path(&folder.join("Downloads"), Some(&file));
    window
        .spawn(cx, async move |cx| {
            let Ok(Ok(Some(path))) = chosen.await else {
                return;
            };
            let writing = cx
                .background_executor()
                .spawn(async move { std::fs::write(&path, text) });
            if let Err(error) = writing.await {
                let told = cx.update(|window, cx| {
                    was_not(say::themes::was_not_saved(), error.to_string(), window, cx);
                });
                if let Err(error) = told {
                    tracing::debug!(%error, "nobody is left to hear about a theme");
                }
            }
        })
        .detach();
}

fn files(cx: &App) -> Control {
    let bright = cx.theme().foreground;
    let has_room = cx.try_global::<Shelf>().is_some_and(Shelf::has_room);
    let words = [
        say::themes::of_the_community(),
        say::themes::save_as_a_file(),
    ];
    let adds = has_room.then(say::themes::add_a_theme);
    let drawn = h_flex()
        .mr(-press::PAD)
        .gap(space::S2)
        .child(
            Button::new(ids::SETTINGS_COMMUNITY_THEMES)
                .label(say::themes::of_the_community())
                .word(cx.theme().muted_foreground, cx)
                .on_click(|_, _, cx| cx.open_url(PAGE)),
        )
        .child(
            Button::new(ids::SETTINGS_SAVE_THEME)
                .label(say::themes::save_as_a_file())
                .word(cx.theme().muted_foreground, cx)
                .on_click(|_, window, cx| save(window, cx)),
        )
        .when(has_room, |files| {
            files.child(
                Button::new(ids::SETTINGS_ADD_THEME)
                    .label(say::themes::add_a_theme())
                    .word(bright, cx)
                    .on_click(|_, window, cx| add(window, cx)),
            )
        });
    Control::says(words.into_iter().chain(adds), drawn)
}

pub(super) fn rows(wished: &LookChoice, cx: &App) -> Vec<Line> {
    let mut rows = Vec::new();
    if wished.follows_system {
        let day = look::wanted(wished, false);
        let night = look::wanted(wished, true);
        rows.push(setting_of(
            say::settings::by_day,
            ids::SETTINGS_BY_DAY,
            day,
            known(|is_dark| !is_dark, cx),
            |look| &mut look.by_day,
            cx,
        ));
        rows.push(setting_of(
            say::settings::by_night,
            ids::SETTINGS_BY_NIGHT,
            night,
            known(|is_dark| is_dark, cx),
            |look| &mut look.by_night,
            cx,
        ));
    } else {
        rows.push(setting_of(
            say::settings::theme,
            ids::SETTINGS_THEME,
            look::wanted(wished, true),
            known(|_| true, cx),
            |look| &mut look.theme,
            cx,
        ));
    }
    rows.push(Line::setting(
        say::themes::themes_of_your_own,
        Aside::told(say::themes::a_theme_is_a_file()),
        files(cx),
        cx,
    ));
    rows
}
