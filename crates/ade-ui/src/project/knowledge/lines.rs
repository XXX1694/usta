use std::collections::HashSet;
use std::path::{Path, PathBuf};

use ade_project::KitKind;
use ade_project::knowledge::{Loads, Note, Owner, Sort, Source};
use ade_words as say;
use ade_words::figures::grouped;

use super::told;
use crate::cockpit::Looked;

const MOST_CLASHES: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fold {
    Memory,
    Skills,
    Agents,
    Servers,
    Usta,
    Hooks,
}

impl Fold {
    pub fn id(self) -> &'static str {
        match self {
            Fold::Memory => "memory",
            Fold::Skills => "skills",
            Fold::Agents => "agents",
            Fold::Servers => "servers",
            Fold::Usta => "usta",
            Fold::Hooks => "hooks",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Fold::Memory => say::knowledge::memory(),
            Fold::Skills => say::project::skills(),
            Fold::Agents => say::project::agents(),
            Fold::Servers => say::knowledge::servers(),
            Fold::Usta => say::knowledge::added_by_usta(),
            Fold::Hooks => say::knowledge::hooks(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    WorthALook,
    AtStart,
    OnTouch,
    NotLoaded,
}

impl Section {
    pub const ALL: [Section; 4] = [
        Section::WorthALook,
        Section::AtStart,
        Section::OnTouch,
        Section::NotLoaded,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Section::WorthALook => say::knowledge::worth_a_look(),
            Section::AtStart => say::knowledge::at_the_start(),
            Section::OnTouch => say::knowledge::when_a_file_is_touched(),
            Section::NotLoaded => say::knowledge::not_loaded_but_there(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opens {
    pub name: String,
    pub file: Option<PathBuf>,
    pub text: Option<String>,
    pub owner: Owner,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    Nothing,
    Fold(Fold),
    Clash(String),
    AllClashes,
    Quiet(String),
    Open(Opens),
    Kit(KitKind, String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Removal {
    Note(PathBuf),
    Kit(KitKind, String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub id: String,
    pub section: Section,
    pub is_inside: bool,
    pub name: String,
    pub label: Option<String>,
    pub right: Option<String>,
    pub note: Option<String>,
    pub is_missing: bool,
    pub is_open: Option<bool>,
    pub hint: Option<String>,
    pub act: Act,
    pub removal: Option<Removal>,
}

impl Line {
    fn new(id: impl Into<String>, section: Section, name: impl Into<String>, act: Act) -> Self {
        Self {
            id: id.into(),
            section,
            is_inside: false,
            name: name.into(),
            label: None,
            right: None,
            note: None,
            is_missing: false,
            is_open: None,
            hint: None,
            act,
            removal: None,
        }
    }

    pub fn key(&self) -> u64 {
        let mut key: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in self.id.bytes() {
            key = (key ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        key
    }
}

pub struct Unfolded<'a> {
    pub folds: &'a HashSet<Fold>,
    pub clash: Option<&'a str>,
    pub all_clashes: bool,
}

pub fn lines(looked: &Looked, unfolded: &Unfolded) -> Vec<Line> {
    let mut told = clashes(looked, unfolded);
    let mut rules: Vec<&Source> = looked.known.of(Sort::Rules).collect();
    rules.sort_by_key(|source| std::cmp::Reverse(source.tokens));
    let (on_touch, at_start): (Vec<&Source>, Vec<&Source>) = rules
        .into_iter()
        .partition(|source| matches!(source.loads, Loads::OnTouch(_)));
    told.extend(at_start.into_iter().map(|rule| {
        let mut line = of_a_source(looked, rule, Section::AtStart);
        line.right = line.right.filter(|_| rule.is_there_from_the_start());
        line
    }));
    told.extend(memory(looked, unfolded));
    for (fold, sort) in [
        (Fold::Skills, Sort::Skill),
        (Fold::Agents, Sort::Agent),
        (Fold::Servers, Sort::Server),
        (Fold::Usta, Sort::Told),
    ] {
        told.extend(folded(looked, unfolded, fold, sort, Section::AtStart));
    }
    told.extend(on_touch.into_iter().map(|rule| {
        let mut line = of_a_source(looked, rule, Section::OnTouch);
        if let Loads::OnTouch(paths) = &rule.loads {
            line.right = Some(paths.join(", "));
        }
        line
    }));
    told.extend(folded(
        looked,
        unfolded,
        Fold::Hooks,
        Sort::Hook,
        Section::NotLoaded,
    ));
    told
}

fn clashes(looked: &Looked, unfolded: &Unfolded) -> Vec<Line> {
    let section = Section::WorthALook;
    let all = looked.clashes.len();
    let shown = match unfolded.all_clashes || all <= MOST_CLASHES + 1 {
        true => all,
        false => MOST_CLASHES,
    };
    let mut told = Vec::new();
    for clash in &looked.clashes[..shown] {
        let mark = clash.mark();
        let is_open = unfolded.clash == Some(mark.as_str());
        let id = format!("clash-{mark}");
        told.push(Line {
            is_open: Some(is_open),
            ..Line::new(&id, section, told::clash(clash), Act::Clash(mark.clone()))
        });
        if !is_open {
            continue;
        }
        for (at, spot) in clash.spots.iter().enumerate() {
            let source = looked
                .known
                .sources
                .iter()
                .find(|source| source.file.as_ref() == Some(&spot.file));
            let owner = source.map_or(Owner::Project, |source| source.owner.clone());
            let name = match spot.text.is_empty() {
                true => spot.name.clone(),
                false => spot.text.clone(),
            };
            let place = format!("{}:{}", spot.name, spot.line);
            told.push(Line {
                is_inside: true,
                label: (!spot.text.is_empty()).then_some(place),
                right: Some(say::knowledge::open().to_owned()),
                ..Line::new(
                    format!("{id}-{at}"),
                    section,
                    name,
                    Act::Open(Opens {
                        name: spot.name.clone(),
                        file: Some(spot.file.clone()),
                        text: None,
                        owner,
                        line: spot.line,
                    }),
                )
            });
        }
        told.push(Line {
            is_inside: true,
            ..Line::new(
                format!("{id}-quiet"),
                section,
                say::knowledge::do_not_show(),
                Act::Quiet(mark),
            )
        });
    }
    if shown < all {
        let more = say::knowledge::more(grouped(all - shown));
        told.push(Line::new("clash-more", section, more, Act::AllClashes));
    }
    told
}

fn folded(
    looked: &Looked,
    unfolded: &Unfolded,
    fold: Fold,
    sort: Sort,
    section: Section,
) -> Vec<Line> {
    let mut sources: Vec<&Source> = looked.known.of(sort).collect();
    let has_tools = matches!(fold, Fold::Skills | Fold::Agents);
    if sources.is_empty() && !has_tools {
        return Vec::new();
    }
    sources.sort_by_key(|source| {
        let is_away = !source.is_there_from_the_start();
        (is_away, std::cmp::Reverse(source.tokens))
    });
    let is_open = unfolded.folds.contains(&fold);
    let weight = looked.known.weight_of(sort);
    let mut told = vec![Line {
        is_open: Some(is_open),
        label: (fold != Fold::Usta).then(|| grouped(sources.len())),
        right: match fold {
            Fold::Servers => Some(say::knowledge::part_of_claude_code().to_owned()),
            Fold::Hooks => Some(say::knowledge::run_commands().to_owned()),
            _ => (weight > 0).then(|| told::weight(weight)),
        },
        ..Line::new(fold.id(), section, fold.title(), Act::Fold(fold))
    }];
    if is_open {
        told.extend(sources.into_iter().enumerate().map(|(at, source)| {
            let mut line = of_a_source(looked, source, section);
            line.is_inside = true;
            line.id = format!("{}-{at}-{}", fold.id(), source.name);
            line.right = line.right.filter(|_| source.is_there_from_the_start());
            line
        }));
    }
    told
}

fn memory(looked: &Looked, unfolded: &Unfolded) -> Vec<Line> {
    let memory = &looked.memory;
    let section = Section::AtStart;
    let is_open = unfolded.folds.contains(&Fold::Memory);
    let weight = looked.known.weight_of(Sort::Memory);
    let mut told = vec![Line {
        is_open: Some(is_open),
        label: (!memory.notes.is_empty()).then(|| grouped(memory.notes.len())),
        right: (weight > 0).then(|| told::weight(weight)),
        note: (!memory.is_on).then(|| say::knowledge::memory_is_off().to_owned()),
        ..Line::new(
            "memory",
            section,
            Fold::Memory.title(),
            Act::Fold(Fold::Memory),
        )
    }];
    if !is_open {
        return told;
    }
    if let (Some(index), true) = (&memory.index, memory.left_out > 0) {
        told.push(Line {
            is_inside: true,
            ..Line::new(
                "memory-end",
                section,
                say::knowledge::end_is_not_read(memory.left_out),
                Act::Open(note_opens("MEMORY.md", index, 1)),
            )
        });
    }
    if !memory.notes.is_empty() {
        let shared = say::knowledge::shared_by_all();
        told.push(Line {
            is_inside: true,
            ..Line::new("memory-shared", section, shared, Act::Nothing)
        });
    }
    if memory.notes.is_empty() && memory.lost.is_empty() {
        let nothing = say::knowledge::remembered_nothing();
        told.push(Line {
            is_inside: true,
            ..Line::new("memory-none", section, nothing, Act::Nothing)
        });
    }
    told.extend(memory.notes.iter().map(|note| of_a_note(note, section)));
    if let Some(index) = &memory.index {
        told.extend(memory.lost.iter().map(|lost| Line {
            is_inside: true,
            is_missing: true,
            note: Some(say::knowledge::line_without_a_note().to_owned()),
            ..Line::new(
                format!("memory-lost-{}-{}", lost.line, lost.name),
                section,
                &lost.name,
                Act::Open(note_opens("MEMORY.md", index, lost.line)),
            )
        }));
    }
    told
}

fn note_opens(name: &str, file: &Path, line: usize) -> Opens {
    Opens {
        name: name.to_owned(),
        file: Some(file.to_path_buf()),
        text: None,
        owner: Owner::Mine,
        line,
    }
}

fn of_a_note(note: &Note, section: Section) -> Line {
    Line {
        is_inside: true,
        label: note.kind.map(|kind| told::kind(kind).to_owned()),
        hint: (!note.about.is_empty()).then(|| note.about.clone()),
        note: (!note.is_in_the_index).then(|| say::knowledge::will_not_find_it().to_owned()),
        removal: Some(Removal::Note(note.file.clone())),
        ..Line::new(
            format!("note-{}", note.file.display()),
            section,
            &note.name,
            Act::Open(note_opens(&note.name, &note.file, 1)),
        )
    }
}

fn of_a_source(looked: &Looked, source: &Source, section: Section) -> Line {
    let is_kit = source.owner == Owner::Project
        && source
            .file
            .as_deref()
            .is_some_and(|file| file.starts_with(looked.places.root.join(".claude")));
    let kit = match source.sort {
        Sort::Skill if is_kit && is_a_skill(source) => Some(KitKind::Skill),
        Sort::Agent if is_kit => Some(KitKind::Agent),
        _ => None,
    };
    let can_be_shown = source.file.is_some() || !source.about.is_empty();
    let is_the_state = source.file.as_ref() == Some(&looked.places.state);
    let named = match source.sort {
        Sort::Told => say::knowledge::instructions_of_the_lead().to_owned(),
        _ => source.name.clone(),
    };
    let act = match kit {
        Some(kind) => Act::Kit(kind, source.name.clone()),
        None if is_the_state || !can_be_shown => Act::Nothing,
        None => Act::Open(Opens {
            name: named.clone(),
            file: source.file.clone(),
            text: source.file.is_none().then(|| source.about.clone()),
            owner: source.owner.clone(),
            line: 1,
        }),
    };
    let hint = match source.sort {
        Sort::Rules => source.seen_at.map(told::loaded),
        Sort::Told => None,
        _ => Some(source.about.clone()).filter(|about| !about.is_empty()),
    };
    Line {
        label: Some(told::label(source, |file| looked.places.name_of(file))),
        right: source.tokens.map(told::weight),
        note: told::not_loaded(source),
        is_missing: matches!(source.loads, Loads::Not(_)),
        hint,
        removal: kit.map(|kind| Removal::Kit(kind, source.name.clone())),
        ..Line::new(
            format!("source-{section:?}-{}", source.name),
            section,
            named,
            act,
        )
    }
}

fn is_a_skill(source: &Source) -> bool {
    let file = source.file.as_deref().and_then(Path::file_name);
    file.is_some_and(|name| name == "SKILL.md")
}
