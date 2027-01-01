use std::fs;
use std::path::Path;

use super::{PICTURES, git, out_of_place, sent, taken_in};

fn one_of_the_gallery() -> String {
    let (_, text) = sent().swap_remove(0);
    text
}

fn why_not(what: &str, text: &str) -> String {
    match taken_in("sent", text) {
        Ok(_) => panic!("a theme with `{what}` is taken in"),
        Err(fault) => fault,
    }
}

fn with(text: &str, key: &str, value: &str) -> String {
    let asked = format!("{key} = ");
    let at = text.lines().position(|line| line.starts_with(&asked));
    let lines = text.lines().enumerate().map(|(line, written)| {
        if Some(line) == at {
            format!("{asked}\"{value}\"")
        } else {
            written.to_owned()
        }
    });
    lines.collect::<Vec<String>>().join("\n") + "\n"
}

#[test]
fn a_theme_that_brings_a_density_or_a_font_is_sent_back() {
    let theme = one_of_the_gallery();
    let brought = [
        ("[pace]\ndensity = \"usual\"", "names a density"),
        ("[pace]\ndensity = \"tight\"", "names a density"),
        ("[pace]\ndensity = \"wide\"", "it says `[pace]`"),
        ("[font]\nui = \"Papyrus\"", "names a font"),
        ("[font]\nmono = \"Menlo\"", "names a font"),
    ];
    for (more, told) in brought {
        let fault = why_not(more, &format!("{theme}\n{more}\n"));
        assert!(fault.contains(told), "{more}: {fault}");
    }
}

#[test]
fn a_theme_without_a_name_or_called_as_a_theme_of_usta_is_sent_back() {
    let theme = one_of_the_gallery();
    let kept = taken_in("sent", &with(&theme, "name", "Қоңыр 2"));
    assert_eq!(kept.err(), None, "letters of any alphabet and digits");
    let refused = [
        ("", "has no name"),
        ("   ", "has no name"),
        ("- -", "has no name"),
        ("Light", "is called as a theme of Usta"),
        ("HIGH CONTRAST", "is called as a theme of Usta"),
        ("Светлая", "is called as a theme of Usta"),
        ("ашық", "is called as a theme of Usta"),
        ("**Qongyr**", "more than letters"),
        ("<img src=x>", "more than letters"),
        ("Qongyr](x)", "more than letters"),
    ];
    for (name, told) in refused {
        let fault = why_not(name, &with(&theme, "name", name));
        assert!(fault.contains(told), "{name}: {fault}");
    }
}

#[test]
fn a_theme_whose_text_is_dimmer_than_its_soft_text_is_sent_back() {
    let theme = one_of_the_gallery();
    let soft = theme.lines().find_map(|line| line.strip_prefix("soft = "));
    let soft = soft.unwrap_or_default().trim_matches('"');
    let quiet = theme.lines().find_map(|line| line.strip_prefix("quiet = "));
    let quiet = quiet.unwrap_or_default().trim_matches('"');
    for dim in [soft, quiet] {
        let fault = why_not(dim, &with(&theme, "text", dim));
        assert!(fault.contains("out of their order"), "{dim}: {fault}");
    }
}

#[test]
fn a_file_with_other_line_ends_is_sent_back_with_the_reason() {
    let theme = one_of_the_gallery();
    let fault = why_not("CRLF", &theme.replace('\n', "\r\n"));
    assert!(fault.contains("its lines end otherwise"), "{fault}");
    let fault = why_not("an empty line at the end", &format!("{theme}\n"));
    assert!(fault.contains("Usta saves nothing there"), "{fault}");
}

fn put(folder: &Path, names: &[&str]) {
    for name in names {
        fs::write(folder.join(name), "").unwrap();
    }
}

fn told_git(folder: &Path, to: &[&str]) {
    let done = git(folder).args(to).output().unwrap();
    assert!(done.status.success(), "git {to:?}: {done:?}");
}

#[test]
fn what_git_ignores_is_no_stranger_and_what_git_holds_or_would_take_is() {
    let room = tempfile::tempdir().unwrap();
    let folder = room.path().join("themes");
    let pictures = folder.join(PICTURES);
    fs::create_dir_all(&pictures).unwrap();
    fs::write(room.path().join(".gitignore"), ".DS_Store\n").unwrap();
    put(&folder, &["README.md", "kesh.toml", ".DS_Store"]);
    put(&pictures, &["kesh.png", ".DS_Store"]);
    told_git(room.path(), &["init", "--quiet"]);
    told_git(room.path(), &["add", "--all"]);
    let none: [&str; 0] = [];
    assert_eq!(out_of_place(&folder), none, "only what git ignores");

    put(&folder, &["notes.txt", "Kesh Two.toml"]);
    put(&pictures, &["draft.png", "kesh.txt"]);
    let strangers = [
        "Kesh Two.toml",
        "notes.txt",
        "previews/draft.png",
        "previews/kesh.txt",
    ];
    assert_eq!(out_of_place(&folder), strangers, "what git would take");

    told_git(room.path(), &["add", "--all"]);
    told_git(room.path(), &["add", "--force", "themes/.DS_Store"]);
    let held: Vec<&str> = [".DS_Store"].into_iter().chain(strangers).collect();
    assert_eq!(out_of_place(&folder), held, "what git holds");

    fs::remove_file(folder.join("README.md")).unwrap();
    assert!(
        out_of_place(&folder).contains(&"README.md".to_owned()),
        "the rules are missed"
    );
}
