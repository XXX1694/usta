use super::places::Places;
use super::runs::shared_by_the_project;
use super::settings::{Settings, State};
use super::source::{Owner, Sort, Source};
use super::sources::Knowledge;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Price<'a> {
    pub name: &'a str,
    pub source: Option<&'a Source>,
    pub tokens: Option<usize>,
}

impl Price<'_> {
    pub fn is_on(&self) -> bool {
        self.source.is_none_or(Source::is_there_from_the_start)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Prices<'a> {
    pub servers: Vec<Price<'a>>,
}

impl Prices<'_> {
    pub fn whole(&self) -> Option<usize> {
        let mut known = self
            .servers
            .iter()
            .filter_map(|price| price.tokens)
            .peekable();
        known.peek()?;
        Some(known.sum())
    }

    pub fn without_data(&self) -> usize {
        let on = self.servers.iter().filter(|price| price.is_on());
        on.filter(|price| price.tokens.is_none()).count()
    }
}

impl Knowledge {
    pub fn prices<'a>(&'a self, counted: &'a [(String, usize)], own: usize) -> Prices<'a> {
        let mut servers: Vec<Price<'_>> = self
            .of(Sort::Server)
            .map(|source| {
                let known = || counted.iter().find(|(name, _)| is_the_same(source, name));
                let tokens = match source.owner {
                    Owner::Usta => Some(own),
                    _ => known().map(|(_, tokens)| *tokens),
                };
                Price {
                    name: &source.name,
                    source: Some(source),
                    tokens: tokens.filter(|_| source.is_there_from_the_start()),
                }
            })
            .collect();
        let is_listed = |name: &str| {
            let listed = self.of(Sort::Server);
            let mut of_others = listed.filter(|source| source.owner != Owner::Usta);
            of_others.any(|source| is_the_same(source, name))
        };
        let others = counted.iter().filter(|(name, _)| !is_listed(name));
        servers.extend(others.map(|(name, tokens)| Price {
            name,
            source: None,
            tokens: Some(*tokens),
        }));
        servers.sort_by_key(|price| {
            let dearest = std::cmp::Reverse(price.tokens);
            (!price.is_on(), dearest, price.name)
        });
        Prices { servers }
    }
}

fn is_the_same(source: &Source, counted: &str) -> bool {
    let counted = as_in_a_tool(counted);
    let own = as_in_a_tool(&source.name);
    match &source.owner {
        Owner::Plugin(plugin) => {
            counted == format!("plugin_{}_{own}", as_in_a_tool(plugin)) || counted == own
        }
        _ => counted == own,
    }
}

fn as_in_a_tool(name: &str) -> String {
    name.chars()
        .map(
            |letter| match letter.is_ascii_alphanumeric() || letter == '-' {
                true => letter,
                false => '_',
            },
        )
        .collect()
}

pub fn servers_not_to_start(places: &Places) -> Option<Vec<String>> {
    let state = State::read(places);
    let settings = Settings::read(places);
    if !state.is_trusted() || !settings.unreadable.is_empty() {
        return None;
    }
    let shared = shared_by_the_project(places, &settings, &state)?;
    let off = shared
        .into_iter()
        .filter(|source| !source.is_there_from_the_start());
    Some(off.map(|source| source.name).collect())
}
