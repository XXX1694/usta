use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use ade_words::{Tongue, said_in};
use gpui_kit::Hsla;

use super::super::accent::dyed;
use super::super::own::{MOST_BYTES, Own};
use super::super::shade::{apart, ratio};
use super::super::{Fonts, Look, name_of, ready};
use super::PAGE;

mod sent_back;

const FOLDER: &str = "themes";
const KIND: &str = "toml";
const RULES: &str = "README.md";
const PICTURES: &str = "previews";
const PICTURE: &str = "png";
const FIRST: usize = 3;
const SEEN_SIDE_BY_SIDE: f32 = 4.0;
const GIT: &str = "/usr/bin/git";
const HELD_OR_TO_BE_TAKEN: [&str; 5] = [
    "ls-files",
    "-z",
    "--cached",
    "--others",
    "--exclude-standard",
];
const OF_ANOTHER_PLACE: [&str; 4] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
];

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

fn git(folder: &Path) -> Command {
    let mut git = Command::new(GIT);
    git.arg("-C").arg(folder);
    for name in OF_ANOTHER_PLACE {
        git.env_remove(name);
    }
    git
}

fn as_git_holds_it(folder: &Path) -> Option<Vec<String>> {
    let told = git(folder).args(HELD_OR_TO_BE_TAKEN).output().ok()?;
    let paths = String::from_utf8_lossy(&told.stdout);
    let paths = paths.split('\0').filter(|path| !path.is_empty());
    let first = |path: &str| path.split('/').next().map(str::to_owned);
    let is_told = told.status.success();
    is_told.then(|| paths.filter_map(first).collect())
}

fn as_it_lies(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let names = entries.map(|entry| entry.file_name());
    names
        .map(|name| name.to_string_lossy().into_owned())
        .collect()
}

fn names_in(folder: &Path) -> Vec<String> {
    let names = as_git_holds_it(folder).unwrap_or_else(|| as_it_lies(folder));
    let is_there = |name: &String| folder.join(name).symlink_metadata().is_ok();
    let names: BTreeSet<String> = names.into_iter().filter(is_there).collect();
    names.into_iter().collect()
}

fn stem_of<'a>(name: &'a str, kind: &str) -> Option<&'a str> {
    name.strip_suffix(kind)?.strip_suffix('.')
}

fn stems(folder: &Path, kind: &str) -> Vec<String> {
    let names = names_in(folder);
    let stems = names.iter().filter_map(|name| stem_of(name, kind));
    stems.map(str::to_owned).collect()
}

fn sent() -> Vec<(String, String)> {
    let read = |stem: String| {
        let file = folder().join(format!("{stem}.{KIND}"));
        let text = fs::read_to_string(&file).unwrap_or_else(|error| panic!("{file:?}: {error}"));
        (stem, text)
    };
    stems(&folder(), KIND).into_iter().map(read).collect()
}

fn first_difference(sent: &str, saved: &str) -> String {
    let (sent_lines, saved_lines) = (sent.lines().count(), saved.lines().count());
    let lines = sent.lines().zip(saved.lines()).enumerate();
    let differs = lines.clone().find(|(_, (sent, saved))| sent != saved);
    match differs {
        Some((at, (sent, saved))) => {
            format!("line {}: it says `{sent}`, Usta saves `{saved}`", at + 1)
        }
        None if sent_lines > saved_lines => {
            let mut more = sent.lines().enumerate().skip(saved_lines);
            let more = more.find(|(_, line)| !line.is_empty());
            let (at, more) = more.unwrap_or((saved_lines, ""));
            format!(
                "line {}: it says `{more}`, Usta saves nothing there",
                at + 1
            )
        }
        None if sent_lines < saved_lines => {
            format!("it has {sent_lines} lines, Usta saves {saved_lines}")
        }
        None => "its lines end otherwise than Usta ends them, with a line feed alone".to_owned(),
    }
}

fn names_of_usta() -> Vec<String> {
    let names = || ready().iter().map(|look| name_of(&look.id).to_lowercase());
    let in_a = |tongue: Tongue| said_in(tongue, || names().collect::<Vec<String>>());
    Tongue::ALL.into_iter().flat_map(in_a).collect()
}

fn fault_of_the_name(name: &str) -> Option<&'static str> {
    let is_plain = |letter: char| letter.is_alphanumeric() || letter == ' ' || letter == '-';
    if !name.chars().any(char::is_alphanumeric) {
        return Some("has no name");
    }
    if !name.chars().all(is_plain) {
        return Some("has a name with more than letters, digits, spaces and hyphens");
    }
    let is_taken = names_of_usta().contains(&name.to_lowercase());
    is_taken.then_some("is called as a theme of Usta is, in one of its languages")
}

fn fault_of_the_inks(look: &Look) -> Option<&'static str> {
    let reads = |ink: Hsla| ratio(ink, look.ground.page);
    let [text, soft, quiet] = [look.ink.text, look.ink.soft, look.ink.quiet].map(reads);
    let in_order = text > soft && soft > quiet;
    (!in_order).then_some("has its text, soft text and quiet text out of their order on the page")
}

fn taken_in(stem: &str, text: &str) -> Result<Own, String> {
    let fault = |what: &str| format!("{FOLDER}/{stem}.{KIND} {what}");
    if text.len() > MOST_BYTES {
        return Err(fault("is too large"));
    }
    let own = Own::read(stem, text);
    let own = own.map_err(|refused| fault(&format!("is refused: {refused:?}")))?;
    if !own.not_known.is_empty() {
        let not_known = format!("names what Usta does not know: {:?}", own.not_known);
        return Err(fault(&not_known));
    }
    if own.moved > 0 {
        let moved = format!("has {} colours that Usta would move to read", own.moved);
        return Err(fault(&moved));
    }
    if dyed(&own.look, own.look.accent.agent).is_none() {
        return Err(fault("has an accent that can be taken for amber or red"));
    }
    if own.density.is_some() {
        return Err(fault(
            "names a density, a theme of the gallery brings colours only: leave [pace] out",
        ));
    }
    if own.look.fonts != Fonts::default() {
        return Err(fault(
            "names a font, a theme of the gallery brings colours only: leave [font] out",
        ));
    }
    if let Some(wrong) = fault_of_the_inks(&own.look).or(fault_of_the_name(&own.name)) {
        return Err(fault(wrong));
    }
    let saved = own.look.written_for_the_gallery(&own.name);
    if saved != text {
        let differs = first_difference(text, &saved);
        let not_as_saved =
            format!("is not what Save as file writes less `[pace]` and `[font]`, {differs}");
        return Err(fault(&not_as_saved));
    }
    Ok(own)
}

fn is_plain(stem: &str) -> bool {
    let is_allowed = |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit();
    let is_a_word = |word: &str| !word.is_empty() && word.chars().all(is_allowed);
    stem.starts_with(|first: char| first.is_ascii_lowercase()) && stem.split('-').all(is_a_word)
}

fn out_of_place(folder: &Path) -> Vec<String> {
    let themes: BTreeSet<String> = stems(folder, KIND).into_iter().collect();
    let plain = themes.iter().filter(|stem| is_plain(stem));
    let expected: BTreeSet<String> = plain
        .map(|stem| format!("{stem}.{KIND}"))
        .chain([RULES.to_owned(), PICTURES.to_owned()])
        .collect();
    let found: BTreeSet<String> = names_in(folder).into_iter().collect();
    let shows_a_theme =
        |name: &String| stem_of(name, PICTURE).is_some_and(|stem| themes.contains(stem));
    let pictures = names_in(&folder.join(PICTURES)).into_iter();
    let strays = pictures.filter(|name| !shows_a_theme(name));
    let strays = strays.map(|name| format!("{PICTURES}/{name}"));
    let wrong = found.symmetric_difference(&expected).cloned();
    wrong.chain(strays).collect()
}

#[test]
fn every_theme_of_the_gallery_is_taken_in_as_it_stands() {
    let sent = sent();
    assert!(sent.len() >= FIRST, "{} themes", sent.len());
    for (stem, text) in &sent {
        if let Err(fault) = taken_in(stem, text) {
            panic!("{fault}");
        }
    }
    assert_eq!(held().len(), ready().len() + sent.len());
}

#[test]
fn the_folder_holds_themes_their_pictures_and_the_rules_and_nothing_else() {
    let strangers: [&str; 0] = [];
    assert_eq!(
        out_of_place(&folder()),
        strangers,
        "small latin letters, digits and hyphens name a theme, a picture shows one"
    );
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
    let mut names = names_of_usta();
    for (stem, text) in sent() {
        let name = Own::read(&stem, &text).map(|own| own.name.to_lowercase());
        let name = name.unwrap_or_else(|refused| panic!("{stem}: {refused:?}"));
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
