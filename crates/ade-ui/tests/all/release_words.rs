use std::fs;

use ade_release::Offer;

use crate::support::release_yard::Yard;

const JOURNALS: [(&str, &str); 3] = [
    ("CHANGELOG.md", include_str!("../../../../CHANGELOG.md")),
    (
        "CHANGELOG.ru.md",
        include_str!("../../../../CHANGELOG.ru.md"),
    ),
    (
        "CHANGELOG.kk.md",
        include_str!("../../../../CHANGELOG.kk.md"),
    ),
];
const RUSSIAN: &str = "По-русски";
const KAZAKH: &str = "Қазақша";
const ONLY_KAZAKH: &str = "әғқңөұүһіӘҒҚҢӨҰҮҺІ";
const INNER: [&str; 5] = ["ade-", "::", ".rs", ".sh", "Б-"];
const OF_GITHUB: &str = "\n## What's Changed\n\
    * feat: a door by @dev in https://github.com/dev/usta/pull/7\n";

fn whats_new(yard: &Yard, version: &str) -> String {
    let told = yard.run("release/whats-new.sh", &[version]);
    assert!(told.status.success(), "{told:?}");
    String::from_utf8(told.stdout).unwrap()
}

fn points<'a>(page: &'a str, mark: &str) -> Vec<&'a str> {
    page.lines().filter(|line| line.starts_with(mark)).collect()
}

fn told_in<'a>(page: &'a str, tongue: &str) -> &'a str {
    let begins = format!("<details><summary>{tongue}</summary>\n\n");
    let rest = page.split_once(&begins).map_or("", |(_, rest)| rest);
    rest.split_once("\n</details>").map_or("", |(told, _)| told)
}

#[test]
fn the_page_of_a_release_begins_with_what_a_person_gets() {
    let yard = Yard::with(&[]);
    let many: String = (1..=9).map(|n| format!("- Thing {n}.\n")).collect();
    let journal = format!(
        "# Changelog\n\n## 9.9.9-beta, today\n\nA small release.\n\n### Added\n\n- A door.\n\n\
         ### Fixed\n\n- A window.\n\n### Known limits\n\n- No roof.\n\n\
         ## 9.9.8-beta, before\n\n{many}\n### Added\n\n- A detail.\n"
    );
    fs::write(yard.path("CHANGELOG.md"), journal).unwrap();
    let in_russian = "# Коротко\n\n## 9.9.9-beta, сегодня\n\nМаленький выпуск.\n\n\
                      - Дверь.\n- Окно.\n\n## 9.9.8-beta, раньше\n\n- Вещь.\n";
    fs::write(yard.path("CHANGELOG.ru.md"), in_russian).unwrap();
    let headlines = "9.9.9|en|A house\n9.9.9|ru|Дом\n9.9.8|en|Things\n";
    fs::write(yard.path("scripts/release/headlines.txt"), headlines).unwrap();
    fs::write(yard.path("bin/xcrun.ticket"), "").unwrap();
    let told = yard.run("release/notes.sh", &["Usta.dmg", "9.9.9"]);
    assert!(told.status.success(), "{told:?}");
    let page = String::from_utf8(told.stdout).unwrap();
    let begins = "<!-- usta en: A house -->\n<!-- usta ru: Дом -->\n\
                  ## A house · Дом\n\nA small release.\n\n- A door.\n- A window.\n\n\
                  <details><summary>По-русски</summary>\n\nМаленький выпуск.\n\n\
                  + Дверь.\n+ Окно.\n\n</details>\n\nEverything that changed is in the";
    assert!(page.starts_with(begins), "{page}");
    assert!(page.find("+ Окно.") < page.find("Download `Usta.dmg`"));
    assert!(
        !page.contains(KAZAKH),
        "a tongue that says nothing is left out"
    );
    let missing = String::from_utf8_lossy(&told.stderr).into_owned();
    assert!(missing.contains("CHANGELOG.kk.md says nothing about 9.9.9"));
    let page = whats_new(&yard, "9.9.8");
    assert_eq!(points(&page, "- ").len(), 7, "{page}");
    assert_eq!(points(told_in(&page, RUSSIAN), "+ "), ["+ Вещь."]);
    assert!(!page.contains("A detail") && !page.contains("A small release"));
    assert_eq!(whats_new(&yard, "9.9"), "");
}

#[test]
fn the_journal_of_this_version_gives_three_to_seven_lines_without_inner_names() {
    let yard = Yard::with(&[]);
    for (name, journal) in JOURNALS {
        fs::write(yard.path(name), journal).unwrap();
    }
    let page = whats_new(&yard, env!("CARGO_PKG_VERSION"));
    let english = points(&page, "- ");
    assert!((3..=7).contains(&english.len()), "{page}");
    let russian = points(told_in(&page, RUSSIAN), "+ ");
    let kazakh = points(told_in(&page, KAZAKH), "+ ");
    let as_many = "says as many points of this version as CHANGELOG.md";
    assert_eq!(russian.len(), english.len(), "CHANGELOG.ru.md {as_many}");
    assert_eq!(kazakh.len(), english.len(), "CHANGELOG.kk.md {as_many}");
    for point in english.iter().chain(&russian).chain(&kazakh) {
        for inner in INNER {
            assert!(!point.contains(inner), "{inner} in {point}");
        }
    }
    let is_kazakh = |point: &&str| point.contains(|letter| ONLY_KAZAKH.contains(letter));
    let is_cyrillic = |point: &&str| point.contains(|letter| ('а'..='я').contains(&letter));
    assert!(russian.iter().all(is_cyrillic), "{russian:?}");
    assert!(!russian.iter().any(is_kazakh), "{russian:?}");
    assert!(kazakh.iter().all(is_kazakh), "{kazakh:?}");
}

#[test]
fn an_usta_that_is_out_reads_the_page_in_one_tongue_only() {
    let yard = Yard::with(&[]);
    fs::write(yard.path("bin/xcrun.ticket"), "").unwrap();
    let reads = |words: usize| {
        let more = "more ".repeat(words);
        let told = |door: &str, window: &str| {
            format!("# Journal\n\n## 9.9.9-beta, today\n\n- {door} {more}.\n- {window} {more}.\n")
        };
        fs::write(yard.path("CHANGELOG.md"), told("A door", "A window")).unwrap();
        fs::write(yard.path("CHANGELOG.ru.md"), told("Дверь", "Окно")).unwrap();
        fs::write(yard.path("CHANGELOG.kk.md"), told("Есік", "Терезе")).unwrap();
        let told = yard.run("release/notes.sh", &["Usta.dmg", "9.9.9"]);
        let page = String::from_utf8(told.stdout).unwrap();
        assert!(page.contains(RUSSIAN) && page.contains(KAZAKH), "{page}");
        let answer = serde_json::json!({ "body": format!("{page}{OF_GITHUB}") });
        (page.chars().count(), Offer::notes_in(&answer.to_string()))
    };
    let (letters, short) = reads(1);
    assert!(letters < 2_000, "{letters}");
    assert_eq!(short, ["feat: a door"]);
    let (letters, long) = reads(140);
    assert!(letters > 4_000, "{letters}");
    let begun: Vec<String> = long
        .iter()
        .map(|line| line.chars().take(8).collect())
        .collect();
    assert_eq!(begun, ["A door m", "A window"]);
}
