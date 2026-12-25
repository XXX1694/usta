use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::page::{Opened, open};
use super::places::{Places, real};
use super::source::{Loads, NotLoaded, Owner, Sort, Source};
use super::sources::Knowledge;

const READ_BY_A_PLUGIN: &str = "AGENTS.md";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeenAs {
    Begun,
    Touched,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    pub file: PathBuf,
    pub owner: Owner,
    pub how: SeenAs,
    pub at: SystemTime,
}

impl Knowledge {
    pub fn settled(mut self, places: &Places, seen: &[Seen]) -> Self {
        let Some(begun) = seen
            .iter()
            .filter(|seen| seen.how == SeenAs::Begun)
            .map(|seen| seen.at)
            .min()
        else {
            return self;
        };
        let mut named: HashMap<PathBuf, &Seen> =
            seen.iter().map(|seen| (real(&seen.file), seen)).collect();
        let is_trusted = self.is_trusted;
        for source in &mut self.sources {
            let (Sort::Rules, Some(file)) = (source.sort, &source.file) else {
                continue;
            };
            if let Some(seen) = named.remove(&real(file)) {
                let is_a_surprise = matches!(source.loads, Loads::Not(_));
                match not_expected(places, file, seen).filter(|_| is_a_surprise) {
                    Some(told) => {
                        *source = Source {
                            included: source.included.take(),
                            ..told
                        }
                    }
                    None => source.seen_at = Some(seen.at),
                }
            } else if source.loads == Loads::AtStart && was_there(file, begun) {
                source.loads = Loads::Not(match is_trusted {
                    true => NotLoaded::Unknown,
                    false => NotLoaded::NotTrusted,
                });
            }
        }
        let mut unexpected: Vec<(PathBuf, &Seen)> = named.into_iter().collect();
        unexpected.sort_by(|left, right| left.0.cmp(&right.0));
        for (file, seen) in unexpected {
            self.sources.extend(not_expected(places, &file, seen));
        }
        self
    }
}

fn was_there(file: &Path, begun: SystemTime) -> bool {
    let is_told_of = file.file_name().is_none_or(|name| name != READ_BY_A_PLUGIN);
    let changed = fs::metadata(file).and_then(|found| found.modified());
    is_told_of && changed.is_ok_and(|changed| changed < begun)
}

fn not_expected(places: &Places, file: &Path, seen: &Seen) -> Option<Source> {
    let Opened::Page(page) = open(file) else {
        return None;
    };
    let loads = match seen.how {
        SeenAs::Begun => Loads::AtStart,
        SeenAs::Touched => Loads::OnTouch(page.paths()),
    };
    let name = places.name_of(file);
    Some(Source {
        seen_at: Some(seen.at),
        ..page.source(Sort::Rules, seen.owner.clone(), name, loads)
    })
}
