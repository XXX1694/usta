use ade_core::Prefs;
use ade_small::{Door, Model, SmallError};
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity, Task, Window};

use super::switch;
use crate::choice::{Hang, Options, choice};
use crate::closed::Part;
use crate::ids;
use crate::local_model::away_from_the_window;
use crate::page::{self, Aside, Leaf};
use crate::prefs;

const ADDRESS: &str = "OLLAMA_HOST";
const FOUND: &str = "small-models";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Found {
    #[default]
    Looking,
    Nobody,
    Elsewhere,
    Models(Vec<Model>),
}

#[derive(Default)]
struct Finder {
    asked: Option<u16>,
    found: Found,
    looking: Option<Task<()>>,
}

impl Finder {
    fn look(&mut self, port: u16, cx: &mut Context<Self>) {
        if self.asked == Some(port) {
            return;
        }
        self.asked = Some(port);
        self.found = Found::Looking;
        let named = std::env::var(ADDRESS).ok().filter(|said| !said.is_empty());
        let is_elsewhere =
            named.is_some_and(|said| matches!(Door::named(&said), Err(SmallError::NotHere)));
        if is_elsewhere {
            self.found = Found::Elsewhere;
            return;
        }
        let told = away_from_the_window(async move {
            let door = Door::on(port);
            if !door.is_open().await {
                return None;
            }
            door.models().await.ok()
        });
        self.looking = Some(cx.spawn(async move |this, cx| {
            let told = told.await.ok().flatten();
            this.update(cx, |this, cx| {
                this.found = told.map_or(Found::Nobody, Found::Models);
                cx.notify();
            })
            .ok();
        }));
    }
}

pub(super) fn small(leaf: Leaf, chosen: &Prefs, window: &mut Window, cx: &mut App) -> Div {
    if !Part::Knowledge.is_open() {
        return gpui_kit::div();
    }
    let local = &chosen.local_model;
    let mut rows = vec![page::setting(
        say::settings::small_jobs,
        Aside {
            regret: Some(say::settings::small_jobs_what().into()),
            told: None,
        },
        switch(
            ids::SETTINGS_SMALL,
            say::settings::small_jobs(),
            local.on,
            |prefs, on| prefs.local_model.on = on,
        ),
        cx,
    )];
    if local.on {
        let finder: Entity<Finder> = window.use_keyed_state(FOUND, cx, |_, _| Finder::default());
        finder.update(cx, |finder, cx| finder.look(local.port, cx));
        let found = finder.read(cx).found.clone();
        let quiet = |said: String, cx: &App| page::quiet_row(ids::SETTINGS_SMALL_TOLD, said, cx);
        match found {
            Found::Looking => {
                rows.push(quiet(say::settings::looking_for_ollama().to_owned(), cx));
            }
            Found::Nobody => rows.push(quiet(say::settings::no_ollama(local.port), cx)),
            Found::Elsewhere => rows.push(quiet(say::settings::only_this_mac().to_owned(), cx)),
            Found::Models(models) => rows.extend(offered(models, &local.name, cx)),
        }
    }
    page::section(leaf, say::settings::local_model(), rows, cx).text_color(cx.theme().foreground)
}

fn offered(models: Vec<Model>, chosen: &str, cx: &App) -> Vec<gpui_kit::Stateful<Div>> {
    let (away, here): (Vec<Model>, Vec<Model>) =
        models.into_iter().partition(|model| model.leaves_this_mac);
    let names: Vec<String> = here.into_iter().map(|model| model.name).collect();
    let mut rows = Vec::new();
    if names.is_empty() {
        let nothing = say::settings::no_local_models();
        rows.push(page::quiet_row(ids::SETTINGS_SMALL_TOLD, nothing, cx));
    } else {
        let current = names.iter().position(|name| name == chosen);
        let all: Vec<Option<usize>> = (0..names.len()).map(Some).collect();
        let label = |at: Option<usize>| {
            let name = at.and_then(|at| names.get(at)).cloned();
            name.unwrap_or_else(|| say::settings::pick_a_model().to_owned())
        };
        let options = Options::named(current, &all, label).unset(current.is_none());
        let known = names.clone();
        let picks = choice(
            ids::SETTINGS_SMALL_MODEL,
            Hang::End,
            options,
            move |at: Option<usize>, cx| {
                if let Some(name) = at.and_then(|at| known.get(at)).cloned() {
                    prefs::change(cx, |prefs| prefs.local_model.name = name);
                }
            },
            cx,
        );
        rows.push(page::setting(
            say::settings::local_model,
            Aside::default(),
            picks,
            cx,
        ));
    }
    if !away.is_empty() {
        let names: Vec<String> = away.into_iter().map(|model| model.name).collect();
        let told = say::settings::goes_to_a_cloud(names.join(", "));
        rows.push(page::quiet_row("settings-small-away", told, cx));
    }
    rows
}
