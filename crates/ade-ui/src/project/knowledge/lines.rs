use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use ade_project::knowledge::{Loads, Memory, Note, Owner, Sort, Source};
use ade_project::{Kit, KitKind};
use ade_words as say;
use ade_words::figures::grouped;

use super::line::{Act, Fold, Line, Opens, Removal, Section};
use super::servers::{Weighing, servers};
use super::{decided, rule, told};
use crate::cockpit::{KeptDecision, Looked};

const MOST_CLASHES: usize = 5;

pub struct Unfolded<'a> {
    pub weighing: &'a Weighing,
    pub folds: &'a HashSet<Fold>,
    pub clash: Option<&'a str>,
    pub all_clashes: bool,
    pub decision: Option<&'a Path>,
    pub decided: &'a [(Arc<KeptDecision>, bool)],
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
        (Fold::Usta, Sort::Told),
    ] {
        if fold == Fold::Usta {
            told.extend(servers(looked, unfolded));
        }
        told.extend(folded(looked, unfolded, fold, sort, Section::AtStart));
    }
    told.extend(on_touch.into_iter().map(|rule| {
        let mut line = of_a_source(looked, rule, Section::OnTouch);
        if let Loads::OnTouch(paths) = &rule.loads {
            line.right = Some(paths.join(", "));
        }
        line
    }));
    told.extend(decided::decided(unfolded, Section::NotLoaded));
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
                over: (!spot.text.is_empty()).then_some(place),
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
                        adds: None,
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
    if all > 0 {
        told.push(Line {
            right: Some(say::knowledge::spends_your_plan().to_owned()),
            ..Line::new(
                "clash-ask",
                section,
                say::knowledge::ask_claude(),
                Act::AskClaude,
            )
        });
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
            Fold::Hooks => Some(say::knowledge::run_commands().to_owned()),
            _ => (weight > 0).then(|| told::weight(weight)),
        },
        ..Line::new(fold.id(), section, fold.title(), Act::Fold(fold))
    }];
    if is_open {
        let inside = sources.into_iter().enumerate().map(|(at, source)| {
            let mut line = of_a_source(looked, source, section);
            line.is_inside = true;
            line.id = format!("{}-{at}-{}", fold.id(), source.name);
            line.right = line.right.filter(|_| source.is_there_from_the_start());
            line
        });
        told.extend(match fold {
            Fold::Hooks => alike_once(inside),
            _ => inside.collect(),
        });
    }
    told
}

fn alike_once(lines: impl Iterator<Item = Line>) -> Vec<Line> {
    let mut told: Vec<(Line, usize)> = Vec::new();
    for line in lines {
        let twin = told.iter_mut().find(|(known, _)| {
            (&known.name, &known.label, &known.note) == (&line.name, &line.label, &line.note)
        });
        let Some((known, times)) = twin else {
            told.push((line, 1));
            continue;
        };
        *times += 1;
        let hints = [known.hint.take(), line.hint];
        let hints: Vec<String> = hints.into_iter().flatten().collect();
        known.hint = (!hints.is_empty()).then(|| hints.join("\n"));
    }
    told.into_iter()
        .map(|(line, times)| match times {
            1 => line,
            _ => Line {
                name: format!("{} ×{times}", line.name),
                ..line
            },
        })
        .collect()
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
    if !memory.notes.is_empty() {
        let shared = say::knowledge::shared_by_all();
        told.push(Line {
            is_inside: true,
            is_long: true,
            ..Line::new("memory-shared", section, shared, Act::Nothing)
        });
    }
    if memory.notes.is_empty() && memory.lost.is_empty() {
        let nothing = say::knowledge::remembered_nothing();
        told.push(Line {
            is_inside: true,
            is_long: true,
            ..Line::new("memory-none", section, nothing, Act::Nothing)
        });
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
    for note in &memory.notes {
        told.push(of_a_note(note, section));
        told.extend(line_for_the_index(memory, note, section));
    }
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
        adds: None,
    }
}

fn line_for_the_index(memory: &Memory, note: &Note, section: Section) -> Option<Line> {
    let line = memory.line_for(note)?;
    let opens = Opens {
        adds: Some(line),
        ..note_opens("MEMORY.md", &memory.index_file(), 1)
    };
    Some(Line {
        is_inside: true,
        is_a_word: true,
        ..Line::new(
            format!("note-line-{}", note.file.display()),
            section,
            say::knowledge::add_the_line(),
            Act::Open(opens),
        )
    })
}

fn of_a_note(note: &Note, section: Section) -> Line {
    Line {
        is_inside: true,
        label: note.kind.map(|kind| told::kind(kind).to_owned()),
        beneath: (!note.about.is_empty()).then(|| note.about.clone()),
        right: note.modified.map(told::age_of),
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

pub(super) fn of_a_source(looked: &Looked, source: &Source, section: Section) -> Line {
    let kit = kit_item(looked, source);
    let can_be_shown = source.file.is_some() || !source.about.is_empty();
    let is_the_state = source.file.as_ref() == Some(&looked.places.state);
    let named = match source.sort {
        Sort::Told => say::knowledge::instructions_of_the_lead().to_owned(),
        _ => source.name.clone(),
    };
    let act = match &kit {
        Some((kind, name)) => Act::Kit(*kind, name.clone()),
        None if is_the_state || !can_be_shown => Act::Nothing,
        None => Act::Open(Opens {
            name: named.clone(),
            file: source.file.clone(),
            text: source.file.is_none().then(|| source.about.clone()),
            owner: source.owner.clone(),
            line: 1,
            adds: None,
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
        removal: kit
            .map(|(kind, name)| Removal::Kit(kind, name))
            .or_else(|| rule::removal(source, &looked.places.root)),
        ..Line::new(
            format!("source-{section:?}-{}", source.name),
            section,
            named,
            act,
        )
    }
}

fn kit_item(looked: &Looked, source: &Source) -> Option<(KitKind, String)> {
    let kind = match source.sort {
        Sort::Skill => KitKind::Skill,
        Sort::Agent => KitKind::Agent,
        _ => return None,
    };
    let file = source.file.as_deref()?;
    let name = Kit::of_project(&looked.places.root).name_of(kind, file)?;
    (source.owner == Owner::Project).then_some((kind, name))
}
