use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use ade_files::search::Hit;
use ade_lsp::Symbol;
use ade_words as say;
use gpui_kit::SharedString;

use super::asked::Sign;
use super::face::Face;
use super::foot::nothing_with;
use super::rows::{Kind, Row, Target, found_row};
use crate::cockpit::{Does, Hand};
use crate::editor::spot::{At, Spot};
use crate::files::marks::{Mark, Marks};

#[derive(Clone, Debug)]
pub(super) struct FileFace {
    pub is_a_file: bool,
    pub name: SharedString,
    pub folder: SharedString,
    pub letters: Vec<Range<usize>>,
    pub mark: Option<Mark>,
    pub depth: usize,
    pub who: Option<SharedString>,
}

#[derive(Clone, Debug)]
pub(super) struct LineFace {
    pub code: SharedString,
    pub lit: Vec<Range<usize>>,
    pub place: SharedString,
}

#[derive(Default)]
pub(super) struct Look {
    pub root: PathBuf,
    pub marks: Marks,
    pub hands: HashMap<PathBuf, Vec<Hand>>,
}

fn parts(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

fn letters_of_the_name(path: &str, letters: &[u32]) -> Vec<Range<usize>> {
    let (_, name) = parts(path);
    let before = path.len() - name.len();
    let mut lit: Vec<Range<usize>> = Vec::new();
    for (count, (at, letter)) in path.char_indices().enumerate() {
        let is_met = u32::try_from(count).is_ok_and(|count| letters.contains(&count));
        if at < before || !is_met {
            continue;
        }
        let place = at - before..at - before + letter.len_utf8();
        match lit.last_mut() {
            Some(last) if last.end == place.start => last.end = place.end,
            _ => lit.push(place),
        }
    }
    lit
}

impl Look {
    pub(super) fn file_row(&self, path: &str, letters: &[u32], spot: Option<Spot>) -> Row {
        let (folder, name) = parts(path);
        let whole = self.root.join(path);
        let hands = self.hands.get(&whole).into_iter().flatten();
        let mut editors = hands.filter(|hand| hand.does == Does::Edits);
        let who = editors.next();
        let who = who.map(|hand| say::code::is_edited_by(&hand.name).into());
        let mark = self.marks.file(path);
        let face = FileFace {
            is_a_file: true,
            name: name.to_owned().into(),
            folder: folder.to_owned().into(),
            letters: letters_of_the_name(path, letters),
            mark,
            depth: 0,
            who,
        };
        let target = Target::File { path: whole, spot };
        let mut row = found_row(name.to_owned(), target, Face::File(Rc::new(face)));
        let mark = mark.map(|mark| SharedString::from(mark.spoken()));
        row.keywords = mark.into_iter().collect();
        row
    }

    pub(super) fn line_row(&self, path: &str, hit: Hit) -> Row {
        let line = usize::try_from(hit.line).unwrap_or(usize::MAX);
        let at = hit.places.first().cloned().map_or(At::Start, At::Bytes);
        let (_, name) = parts(path);
        let face = LineFace {
            code: hit.shown.clone().into(),
            lit: hit.lit,
            place: format!("{name}:{line}").into(),
        };
        let target = Target::File {
            path: self.root.join(path),
            spot: Some(Spot { line, at }),
        };
        let label = format!("{}, {path}:{line}", hit.shown);
        found_row(label, target, Face::Line(Rc::new(face)))
    }
}

pub(super) fn symbol_row(symbol: &Symbol, is_here: bool, letters: Vec<Range<usize>>) -> Row {
    let spot = Spot {
        line: symbol.target.place.start.line + 1,
        at: At::Wide(symbol.target.place.start.wide..symbol.target.place.start.wide),
    };
    let file = symbol.target.path.file_name().unwrap_or_default();
    let place = match is_here {
        true => spot.line.to_string(),
        false => format!("{}:{}", file.to_string_lossy(), spot.line),
    };
    let of = symbol.of.clone().filter(|_| !is_here);
    let face = FileFace {
        is_a_file: false,
        name: symbol.name.clone().into(),
        folder: of.unwrap_or_default().into(),
        letters,
        mark: None,
        depth: if is_here { symbol.depth } else { 0 },
        who: Some(place.into()),
    };
    let target = Target::File {
        path: symbol.target.path.clone(),
        spot: Some(spot),
    };
    found_row(symbol.name.clone(), target, Face::File(Rc::new(face)))
}

pub(super) fn rest_row(kind: Kind, left: usize) -> Row {
    let label = say::commands::so_many_more(left);
    found_row(label, Target::Rest(kind), Face::Quiet)
}

pub(super) fn in_text_row(words: &str, is_instead: bool) -> Row {
    let label = say::commands::search_the_text(words);
    let target = Target::InText(words.to_owned());
    let sign = Sign::Text.letter();
    let face = match is_instead {
        true => Face::Instead(sign),
        false => Face::Sign(sign),
    };
    found_row(label, target, face)
}

pub(super) fn nowhere_row(told: String) -> Row {
    found_row(told, Target::Nowhere, Face::Quiet)
}

pub(super) fn nothing_row(words: &str) -> Row {
    found_row(nothing_with(words), Target::Nowhere, Face::Nothing)
}

pub(super) fn spot_row(path: &Path, spot: &Spot, lines: usize) -> Row {
    let label = match spot.line {
        line if line <= lines => say::commands::line_there(line),
        line => say::commands::line_beyond(line, lines),
    };
    let target = Target::File {
        path: path.to_owned(),
        spot: Some(spot.clone()),
    };
    found_row(label, target, Face::Plain)
}

pub(super) fn new_file_row(root: &Path, in_front: Option<&Path>, typed: &str) -> Row {
    let beside = in_front.filter(|path| path.starts_with(root));
    let folder = match beside.and_then(Path::parent) {
        Some(folder) if !typed.contains('/') => folder,
        _ => root,
    };
    let end = beside
        .and_then(Path::extension)
        .and_then(|end| end.to_str());
    let (_, last) = parts(typed);
    let name = match end {
        Some(end) if !last.contains('.') => format!("{typed}.{end}"),
        _ => typed.to_owned(),
    };
    let shown = folder.strip_prefix(root).unwrap_or(folder);
    let label = match shown.as_os_str().is_empty() {
        true => say::commands::new_file_named(&name),
        false => say::commands::new_file_named_in(&name, shown.display()),
    };
    let folder = folder.to_owned();
    found_row(label, Target::NewFile { folder, name }, Face::Plain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_letters_of_the_name_are_lit_and_not_those_of_the_folder() {
        let lit = |path: &str, letters: &[u32]| {
            let (_, name) = parts(path);
            let lit = letters_of_the_name(path, letters).into_iter();
            lit.map(|place| name[place].to_owned()).collect::<Vec<_>>()
        };
        assert_eq!(lit("lib/split.dart", &[4, 5, 6]), ["spl"]);
        assert_eq!(lit("lib/split.dart", &[0, 4, 8, 10]), ["s", "t", "d"]);
        assert_eq!(lit("цены/цена.rs", &[5, 6]), ["це"]);
        assert!(lit("lib/split.dart", &[]).is_empty());
    }

    #[test]
    fn a_new_file_stands_beside_the_open_one() {
        let root = Path::new("/work/shop");
        let front = root.join("lib/split/split.dart");
        let row = |typed: &str, front: Option<&Path>| {
            let row = new_file_row(root, front, typed);
            let place = match row.target {
                Target::NewFile { folder, name } => folder.join(name).display().to_string(),
                _ => String::new(),
            };
            (row.label.to_string(), place)
        };
        let (label, place) = row("basket", Some(&front));
        assert_eq!(label, "New file basket.dart in lib/split");
        assert_eq!(place, "/work/shop/lib/split/basket.dart");
        let (label, place) = row("lib/basket.md", Some(&front));
        assert_eq!(label, "New file lib/basket.md");
        assert_eq!(place, "/work/shop/lib/basket.md");
        assert_eq!(row("notes", None).1, "/work/shop/notes");
        let elsewhere = Path::new("/etc/hosts.conf");
        assert_eq!(row("notes", Some(elsewhere)).1, "/work/shop/notes");
    }
}
