use super::places::Places;
use super::plugins::plugins;
use super::runs::servers;
use super::settings::{Settings, State};
use super::source::{Loads, Owner, Sort, Source};

const OF_A_PLUGIN: &str = "plugin:";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServersHere {
    pub sources: Vec<Source>,
    pub can_be_counted: bool,
}

pub fn servers_here(places: &Places, own: &[&str]) -> ServersHere {
    let settings = Settings::read(places);
    let state = State::read(places);
    let plugins = plugins(places, &settings, &state).unwrap_or_default();
    let mut sources = servers(places, &settings, &state, &plugins);
    let own = own.iter();
    sources.extend(own.map(|name| Source::new(Sort::Server, Owner::Usta, *name, Loads::AtStart)));
    ServersHere {
        sources,
        can_be_counted: state.is_trusted() && settings.unreadable.is_empty(),
    }
}

impl ServersHere {
    pub fn source_of(&self, listed: &str) -> Option<&Source> {
        let of_a_plugin = listed
            .strip_prefix(OF_A_PLUGIN)
            .and_then(|rest| rest.split_once(':'));
        if let Some((plugin, name)) = of_a_plugin {
            let is_it = |source: &&Source| {
                source.owner == Owner::Plugin(plugin.to_owned()) && source.name == name
            };
            return self.sources.iter().find(is_it);
        }
        let named = || self.sources.iter().filter(|source| source.name == listed);
        let written_out = named().find(|source| !matches!(source.owner, Owner::Plugin(_)));
        written_out.or_else(|| named().next())
    }
}
