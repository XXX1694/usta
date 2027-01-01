use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use ade_core::Density;
use gpui_kit::Hsla;

use super::super::accent::dyed;
use super::super::own::{MOST_BYTES, Own};
use super::super::shade::apart;
use super::super::{Look, name_of, ready};
use super::PAGE;

const FOLDER: &str = "themes";
const KIND: &str = "toml";
const RULES: &str = "README.md";
const PICTURES: &str = "previews";
const PICTURE: &str = "png";
const FIRST: usize = 3;
const SEEN_SIDE_BY_SIDE: f32 = 4.0;

static HELD: LazyLock<Vec<Look>> = LazyLock::new(|| {
    let sent = sent().into_iter();
    let sent = sent.filter_map(|(stem, text)| Some(Own::read(&stem, &text).ok()?.look));
    ready().iter().cloned().chain(sent).collect()
});

pub(crate) fn held() -> &'static [Look] {
    &HELD
}

fn folder() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    root.join(FOLDER)
}

fn names_in(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).unwrap_or_else(|error| panic!("{folder:?}: {error}"));
    let names = entries.flatten().map(|entry| entry.file_name());
    let mut names: Vec<String> = names
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn stems(folder: &Path, kind: &str) -> Vec<String> {
    let stem = |name: String| Some(name.strip_suffix(kind)?.strip_suffix('.')?.to_owned());
    names_in(folder).into_iter().filter_map(stem).collect()
}

fn sent() -> Vec<(String, String)> {
    let read = |stem: String| {
        let file = folder().join(format!("{stem}.{KIND}"));
        let text = fs::read_to_string(&file).unwrap_or_else(|error| panic!("{file:?}: {error}"));
        (stem, text)
    };
    stems(&folder(), KIND).into_iter().map(read).collect()
}

fn read(stem: &str, text: &str) -> Own {
    let read = Own::read(stem, text);
    read.unwrap_or_else(|refused| panic!("{FOLDER}/{stem}.{KIND} is refused: {refused:?}"))
}

fn first_difference(sent: &str, saved: &str) -> String {
    let lines = sent.lines().zip(saved.lines()).enumerate();
    let differs = lines.clone().find(|(_, (sent, saved))| sent != saved);
    match differs {
        Some((at, (sent, saved))) => {
            format!("line {}: it says `{sent}`, Usta saves `{saved}`", at + 1)
        }
        None => format!(
            "it has {} lines, Usta saves {}",
            sent.lines().count(),
            saved.lines().count()
        ),
    }
}

#[test]
fn every_theme_of_the_gallery_is_read_as_a_theme_of_ones_own_and_no_colour_of_it_is_moved() {
    let sent = sent();
    assert!(sent.len() >= FIRST, "{} themes", sent.len());
    for (stem, text) in &sent {
        assert!(text.len() <= MOST_BYTES, "{stem} is too large");
        let own = read(stem, text);
        assert!(
            own.not_known.is_empty(),
            "{stem}: Usta does not know {:?}",
            own.not_known
        );
        assert_eq!(
            own.moved, 0,
            "{stem}: so many colours do not read where Usta shows them"
        );
        assert!(
            dyed(&own.look, own.look.accent.agent).is_some(),
            "{stem}: the accent can be taken for amber or red"
        );
    }
    assert_eq!(held().len(), ready().len() + sent.len());
}

#[test]
fn a_theme_of_the_gallery_is_the_file_that_usta_saves() {
    for (stem, text) in sent() {
        let own = read(&stem, &text);
        let saved = own
            .look
            .written(&own.name, own.density.unwrap_or(Density::Usual));
        assert!(
            saved == text,
            "{FOLDER}/{stem}.{KIND} is not as Save as file writes it, {}",
            first_difference(&text, &saved)
        );
    }
}

fn is_plain(stem: &str) -> bool {
    let is_allowed = |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit();
    let is_a_word = |word: &str| !word.is_empty() && word.chars().all(is_allowed);
    stem.starts_with(|first: char| first.is_ascii_lowercase()) && stem.split('-').all(is_a_word)
}

#[test]
fn the_folder_holds_themes_their_pictures_and_the_rules_and_nothing_else() {
    let themes: BTreeSet<String> = stems(&folder(), KIND).into_iter().collect();
    let themes_named = themes.iter().map(|stem| format!("{stem}.{KIND}"));
    let expected: BTreeSet<String> = themes_named
        .chain([RULES.to_owned(), PICTURES.to_owned()])
        .collect();
    let found: BTreeSet<String> = names_in(&folder()).into_iter().collect();
    assert_eq!(found, expected);
    for stem in &themes {
        assert!(
            is_plain(stem),
            "{stem}: small latin letters, digits, hyphens"
        );
    }
    let pictures = folder().join(PICTURES);
    let drawn = stems(&pictures, PICTURE);
    assert_eq!(drawn.len(), names_in(&pictures).len(), "only pictures");
    for picture in drawn {
        assert!(
            themes.contains(&picture),
            "a picture of no theme: {picture}"
        );
    }
    assert!(
        PAGE.ends_with(&format!("/{FOLDER}")),
        "the link of Settings"
    );
}

fn principal(look: &Look) -> [Hsla; 3] {
    [look.ground.page, look.ink.text, look.accent.agent]
}

#[test]
fn no_theme_of_the_gallery_is_called_or_looks_like_another_look() {
    let gallery = &held()[ready().len()..];
    let mut names: Vec<String> = ready()
        .iter()
        .map(|look| name_of(&look.id).to_lowercase())
        .collect();
    for (stem, text) in sent() {
        let name = read(&stem, &text).name.to_lowercase();
        assert!(!names.contains(&name), "{stem}: the name {name} is taken");
        names.push(name);
    }
    for look in gallery {
        for other in held().iter().filter(|other| other.id != look.id) {
            let pairs = principal(look).into_iter().zip(principal(other));
            let far = pairs.map(|(one, other)| apart(one, other));
            let far = far.fold(0.0, f32::max);
            assert!(
                far >= SEEN_SIDE_BY_SIDE,
                "{} is a copy of {}: its page, text and accent are {far:.1} apart at most",
                look.id,
                other.id
            );
        }
    }
}
