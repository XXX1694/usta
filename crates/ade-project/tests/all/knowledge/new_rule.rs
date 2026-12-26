use std::fs;

use ade_project::knowledge::{
    About, LONGEST_RULE, Loads, Meets, NewRule, RULES, forget_rule, is_a_rule_of, kept_of,
    refuse_rule, refused_rules, remember_kept, was_refused,
};

use super::home::Home;

const GENERATED: &str = "Не трогать сгенерированные файлы.";

fn rule(text: &str, paths: &[&str]) -> NewRule {
    NewRule::of(text, paths.iter().map(|path| (*path).to_owned())).unwrap()
}

#[test]
fn a_rule_is_a_file_that_every_new_session_reads() {
    let home = Home::new();
    let root = home.places.root.clone();
    let file = rule(GENERATED, &[]).keep(&root).unwrap();
    assert_eq!(file.parent().unwrap(), root.join(".claude/rules"));
    let name = file.file_name().unwrap().to_str().unwrap();
    assert_eq!(name, "ne-trogat-sgenerirovannye-fayly.md");
    assert_eq!(fs::read_to_string(&file).unwrap(), format!("{GENERATED}\n"));
    let known = home.knows();
    let source = known
        .sources
        .iter()
        .find(|it| it.file.as_ref() == Some(&file));
    assert_eq!(source.unwrap().loads, Loads::AtStart);
}

#[test]
fn a_rule_about_some_files_waits_for_them() {
    let home = Home::new();
    let root = home.places.root.clone();
    let new = rule("Run the generator instead.", &["**/*.g.dart", "./lib/**"]);
    let file = new.keep(&root).unwrap();
    let text = fs::read_to_string(&file).unwrap();
    assert_eq!(
        text,
        "---\npaths:\n  - \"**/*.g.dart\"\n  - \"lib/**\"\n---\n\nRun the generator instead.\n"
    );
    let known = home.knows();
    let source = known
        .sources
        .iter()
        .find(|it| it.file.as_ref() == Some(&file));
    let paths = vec!["**/*.g.dart".to_owned(), "lib/**".to_owned()];
    assert_eq!(source.unwrap().loads, Loads::OnTouch(paths));
}

#[test]
fn two_rules_of_one_name_stand_side_by_side() {
    let home = Home::new();
    let root = home.places.root.clone();
    let first = rule("Keep it short and plain in chat today", &[]);
    let second = rule("Keep it short and plain in chat tomorrow", &[]);
    let (first, second) = (first.keep(&root).unwrap(), second.keep(&root).unwrap());
    assert_ne!(first, second);
    assert!(fs::read_to_string(first).unwrap().contains("today"));
}

#[test]
fn the_same_rule_and_the_opposite_one_are_known_before_it_is_written() {
    let home = Home::new();
    home.write(
        "harbor/CLAUDE.md",
        "# Rules\n\n- Не трогай сгенерированных файлов\n- Always run `make fmt`.\n",
    );
    let known = home.knows();
    let Meets::TheSame(spot) = rule(GENERATED, &[]).meets(&known) else {
        panic!("the same wish stands in line 3");
    };
    assert_eq!((spot.name.as_str(), spot.line), ("CLAUDE.md", 3));
    let Meets::Against(clash) = rule("Never run `make fmt`.", &[]).meets(&known) else {
        panic!("the opposite stands in line 4");
    };
    let what = "make fmt".to_owned();
    assert_eq!(clash.about, About::Opposed { what });
    assert_eq!((clash.spots.len(), clash.spots[0].line), (1, 4));
    let new = rule("Ask before a new package is added.", &[]);
    assert_eq!(new.meets(&known), Meets::Nothing);
}

#[test]
fn a_rule_about_files_quarrels_with_what_is_always_there() {
    let home = Home::new();
    home.write("harbor/CLAUDE.md", "Always use `unwrap`.\n");
    let new = rule("Never use `unwrap`.", &["src/**"]);
    assert!(matches!(new.meets(&home.knows()), Meets::Against(_)));
}

#[test]
fn what_is_written_is_one_plain_line_without_keys_and_tricks() {
    let new = rule(
        "- Keep\n\n  the \u{202e}API small",
        &["/etc/**", "../out", "src/**"],
    );
    assert!(!new.text.contains(['\n', '\u{202e}']), "{}", new.text);
    assert!(new.text.starts_with("Keep the "), "{}", new.text);
    assert_eq!(new.paths, ["src/**"]);
    let key = format!("Use sk-ant-api03-{}", "a1B2".repeat(12));
    assert!(!rule(&key, &[]).text.contains("a1B2a1B2"));
    assert!(NewRule::of(" - ", []).is_none());
}

#[test]
fn a_long_rule_is_never_cut_and_never_written() {
    let home = Home::new();
    let root = home.places.root.clone();
    let tail = "except the migrations";
    let long = rule(&format!("{}{tail}", "word ".repeat(100)), &[]);
    assert!(long.text.ends_with(tail), "{}", long.text);
    assert_eq!(long.length(), 500 + tail.len());
    assert!(long.is_too_long());
    assert!(long.keep(&root).is_err());
    assert!(!root.join(RULES).exists());
    let longest = rule(&format!("{}яя", "я ".repeat(LONGEST_RULE / 2 - 1)), &[]);
    assert_eq!(longest.length(), LONGEST_RULE);
    assert!(!longest.is_too_long());
    assert!(longest.keep(&root).is_ok());
}

#[test]
fn a_kept_offer_is_known_by_itself_whatever_became_of_its_words() {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("harbor/.claude/rules/имя с пробелом.md");
    assert_eq!(kept_of(home.path(), "harbor", "offer-1"), None);
    remember_kept(home.path(), "harbor", "offer-1", &file).unwrap();
    remember_kept(
        home.path(),
        "harbor",
        "offer-2",
        &home.path().join("two.md"),
    )
    .unwrap();
    remember_kept(home.path(), "harbor", "offer-1", &file).unwrap();
    assert_eq!(kept_of(home.path(), "harbor", "offer-1"), Some(file));
    assert_eq!(kept_of(home.path(), "harbor", "offer"), None);
    assert_eq!(kept_of(home.path(), "tide", "offer-1"), None);
    assert!(refused_rules(home.path(), "harbor").is_empty());
}

#[test]
fn a_no_is_remembered_for_the_project_and_for_other_words() {
    let home = tempfile::tempdir().unwrap();
    assert!(refused_rules(home.path(), "harbor").is_empty());
    refuse_rule(home.path(), "harbor", GENERATED).unwrap();
    refuse_rule(home.path(), "harbor", GENERATED).unwrap();
    let refused = refused_rules(home.path(), "harbor");
    assert_eq!(refused, [GENERATED]);
    assert!(was_refused(&refused, "Не трогай сгенерированных файлов"));
    assert!(!was_refused(&refused, "Не трогай тесты"));
    assert!(refused_rules(home.path(), "tide").is_empty());
}

#[test]
fn only_a_rule_of_the_project_can_be_deleted_here() {
    let home = Home::new();
    let root = home.places.root.clone();
    let file = rule(GENERATED, &[]).keep(&root).unwrap();
    let main = home.write("harbor/CLAUDE.md", "Rules.\n");
    let secret = home.write("secret.md", "mine\n");
    let link = root.join(".claude/rules/out.md");
    std::os::unix::fs::symlink(&secret, &link).unwrap();
    for other in [
        &main,
        &secret,
        &link,
        &root.join(".claude/rules/../../CLAUDE.md"),
    ] {
        let gone = forget_rule(&root, other, |file| fs::remove_file(file));
        assert!(gone.is_err(), "{}", other.display());
    }
    assert!(main.is_file() && secret.is_file());
    assert!(is_a_rule_of(&root, &file));
    forget_rule(&root, &file, |file| fs::remove_file(file)).unwrap();
    assert!(!file.exists());
}
