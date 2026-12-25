use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use super::allows::{Allow, allows};
use super::listed::{agents, skills};
use super::memory::{INDEX, index_read, memory_folder};
use super::places::Places;
use super::plugins::plugins;
use super::rules::rules;
use super::runs::{hooks, servers};
use super::settings::{Settings, State};
use super::source::{Loads, NotLoaded, Owner, Sort, Source};
use super::weight::tokens;

const WINDOW: usize = 200_000;
const SHARE_OF_THE_WINDOW: f64 = 0.01;

#[derive(Clone, Copy, Debug)]
pub struct SaidByUsta<'a> {
    pub texts: &'a [(&'a str, &'a str)],
    pub hook_mark: &'a str,
    pub servers: &'a [&'a str],
}

#[derive(Clone, Debug, Default)]
pub struct Knowledge {
    pub sources: Vec<Source>,
    pub most_for_skills: usize,
    pub are_plugins_unread: bool,
    pub is_trusted: bool,
    pub unreadable: Vec<PathBuf>,
    pub(super) allows: Vec<Allow>,
}

pub fn knowledge(places: &Places, tree: &[String], usta: &SaidByUsta) -> Knowledge {
    let settings = Settings::read(places);
    let state = State::read(places);
    let known = plugins(places, &settings, &state);
    let are_plugins_unread = known.is_err();
    let plugins = known.unwrap_or_default();
    let mut sources = rules(places, &settings, &state, tree);
    sources.extend(memory(places, &settings, &state));
    sources.extend(skills(places, &settings, &plugins));
    sources.extend(agents(places, &plugins));
    sources.extend(servers(places, &settings, &state, &plugins));
    sources.extend(hooks(&settings, &plugins, usta.hook_mark));
    sources.extend(
        usta.servers
            .iter()
            .map(|name| Source::new(Sort::Server, Owner::Usta, *name, Loads::AtStart)),
    );
    sources.extend(usta.texts.iter().map(|(name, text)| told(name, text)));
    Knowledge {
        sources,
        most_for_skills: most_for_skills(&settings),
        are_plugins_unread,
        is_trusted: state.is_trusted(),
        allows: allows(places, &settings),
        unreadable: settings.unreadable,
    }
}

fn memory(places: &Places, settings: &Settings, state: &State) -> Option<Source> {
    let file = memory_folder(places, settings, state).join(INDEX);
    let text = fs::read_to_string(&file).ok()?;
    let is_on = settings.last("autoMemoryEnabled") != Some(&Value::Bool(false));
    let loads = match is_on {
        true => Loads::AtStart,
        false => Loads::Not(NotLoaded::SwitchedOff),
    };
    Some(Source {
        file: Some(file),
        tokens: Some(tokens(index_read(&text).0)),
        lines: text.lines().count(),
        letters: text.chars().count(),
        ..Source::new(Sort::Memory, Owner::Mine, INDEX, loads)
    })
}

fn told(name: &str, text: &str) -> Source {
    Source {
        about: text.trim().to_owned(),
        tokens: Some(tokens(text.trim())),
        lines: text.trim().lines().count(),
        letters: text.trim().chars().count(),
        ..Source::new(Sort::Told, Owner::Usta, name, Loads::AtStart)
    }
}

fn most_for_skills(settings: &Settings) -> usize {
    let share = settings
        .last("skillListingBudgetFraction")
        .and_then(Value::as_f64)
        .filter(|share| (0.0..=1.0).contains(share))
        .unwrap_or(SHARE_OF_THE_WINDOW);
    (WINDOW as f64 * share) as usize
}

impl Knowledge {
    pub fn of(&self, sort: Sort) -> impl Iterator<Item = &Source> {
        self.sources
            .iter()
            .filter(move |source| source.sort == sort)
    }

    pub fn weight_of(&self, sort: Sort) -> usize {
        let whole = self.weighed(|source| source.sort == sort);
        match sort {
            Sort::Skill => whole.min(self.most_for_skills),
            _ => whole,
        }
    }

    pub(super) fn weighed(&self, counts: impl Fn(&Source) -> bool) -> usize {
        self.sources
            .iter()
            .filter(|source| source.is_there_from_the_start() && counts(source))
            .filter_map(|source| source.tokens)
            .sum()
    }
}
