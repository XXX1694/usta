mod commands;
mod dead;
mod heavy;
mod manager;
mod missing;
mod numbers;
mod opposed;
mod text;
mod twice;

use std::collections::HashSet;
use std::path::PathBuf;

use super::places::Places;
use super::source::Source;
use super::sources::Knowledge;
use text::Text;

const BEGINS: u64 = 0xcbf2_9ce4_8422_2325;
const GROWS: u64 = 0x0000_0100_0000_01b3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Manager {
    Npm,
    Pnpm,
    Yarn,
    Bun,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Measure {
    Indent,
    LineLength,
    FileLength,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum About {
    Opposed {
        what: String,
    },
    Allowed {
        command: String,
    },
    Numbers {
        of: Measure,
        first: u32,
        second: u32,
    },
    NoFile {
        path: String,
    },
    NoCommand {
        command: String,
        place: String,
    },
    OtherManager {
        said: Manager,
        used: Manager,
    },
    Dead {
        pattern: String,
    },
    Twice {
        more: usize,
    },
    ManyLines {
        lines: usize,
        advice: usize,
    },
    ManyLetters {
        letters: usize,
        advice: usize,
    },
    LongMemory {
        left_out: usize,
    },
    ManySkills {
        tokens: usize,
        most: usize,
    },
    ManyAgents {
        tokens: usize,
        most: usize,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub file: PathBuf,
    pub name: String,
    pub line: usize,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clash {
    pub about: About,
    pub spots: Vec<Spot>,
}

pub struct Ground<'a> {
    pub places: &'a Places,
    pub tree: &'a [String],
    pub ignored: &'a dyn Fn(&[String]) -> HashSet<String>,
}

impl Spot {
    fn of(source: &Source, line: usize, text: &str) -> Self {
        Self {
            file: source.file.clone().unwrap_or_default(),
            name: source.name.clone(),
            line,
            text: text.trim().to_owned(),
        }
    }

    fn whole(source: &Source) -> Self {
        Self::of(source, 1, "")
    }
}

impl About {
    fn turn(&self) -> u8 {
        match self {
            About::Opposed { .. } => 0,
            About::Allowed { .. } => 1,
            About::Numbers { .. } => 2,
            About::NoFile { .. } => 3,
            About::NoCommand { .. } => 4,
            About::OtherManager { .. } => 5,
            About::Dead { .. } => 6,
            About::Twice { .. } => 7,
            About::ManyLines { .. }
            | About::ManyLetters { .. }
            | About::LongMemory { .. }
            | About::ManySkills { .. }
            | About::ManyAgents { .. } => 8,
        }
    }

    fn mark(&self) -> String {
        match self {
            About::Twice { .. } | About::ManySkills { .. } | About::ManyAgents { .. } => {
                self.turn().to_string()
            }
            About::ManyLines { .. } | About::ManyLetters { .. } | About::LongMemory { .. } => {
                "weight".to_owned()
            }
            about => format!("{about:?}"),
        }
    }
}

impl Clash {
    pub fn mark(&self) -> String {
        let mut mark = BEGINS;
        let mut add = |text: &str| {
            for byte in text.bytes().chain([0]) {
                mark = (mark ^ u64::from(byte)).wrapping_mul(GROWS);
            }
        };
        add(&self.about.mark());
        for spot in &self.spots {
            add(&spot.name);
            add(&spot.text);
        }
        format!("{mark:016x}")
    }
}

pub fn clashes(known: &Knowledge, ground: &Ground) -> Vec<Clash> {
    let pages = text::pages(known);
    let texts: Vec<Text> = pages.iter().map(text::Page::text).collect();
    let together: Vec<&Text> = texts.iter().filter(|text| text.is_always_there()).collect();
    let shared: Vec<&Text> = texts
        .iter()
        .filter(|text| text.is_of_the_project())
        .collect();
    let mut found = opposed::opposed(&together);
    found.extend(opposed::allowed(&together, &known.allows));
    found.extend(numbers::numbers(&together));
    found.extend(missing::missing(&texts, ground));
    found.extend(commands::commands(&shared, ground));
    found.extend(manager::manager(&shared, ground));
    found.extend(dead::dead(known, ground));
    found.extend(twice::twice(&together));
    found.extend(heavy::heavy(known));
    found.sort_by_key(|clash| clash.about.turn());
    found
}

pub(super) fn met_by(
    known: &Knowledge,
    new: &Source,
    whole: String,
    is_the_same: impl Fn(&str) -> bool,
) -> Option<Clash> {
    let pages = text::pages(known);
    let own = text::Page::new(new, whole);
    let texts: Vec<Text> = pages.iter().map(text::Page::text).collect();
    let own = own.text();
    for text in &texts {
        let mut said = text.said.iter().filter(|said| !said.is_code);
        if let Some(said) = said.find(|said| is_the_same(said.text)) {
            return Some(Clash {
                about: About::Twice { more: 0 },
                spots: vec![Spot::of(text.source, said.number, said.text)],
            });
        }
    }
    let there = texts.iter().filter(|text| text.is_always_there());
    let together: Vec<&Text> = there.chain([&own]).collect();
    let mut found = opposed::opposed(&together);
    found.extend(numbers::numbers(&together));
    found.into_iter().find_map(|mut clash| {
        let is_new = |spot: &Spot| spot.file == PathBuf::new() && spot.name == new.name;
        let is_mine = clash.spots.iter().any(is_new);
        clash.spots.retain(|spot| !is_new(spot));
        (is_mine && !clash.spots.is_empty()).then_some(clash)
    })
}
