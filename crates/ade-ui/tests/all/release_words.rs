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
const LIST: &str = "## What's Changed";
const TAG: &str = "v9.9.9-beta.1";
const AN_USTA_THAT_IS_OUT_READS: usize = 4_000;
const SHOWN_AT_MOST: usize = 12;
const LONGEST_LINE_OF_GITHUB: usize = 172;
const ABOVE_THE_LIST_AT_MOST: usize = 1_900;

struct Said {
    out: String,
    err: String,
}

fn said(yard: &Yard, script: &str, args: &[&str]) -> Said {
    let told = yard.run(script, args);
    assert!(told.status.success(), "{told:?}");
    Said {
        out: String::from_utf8(told.stdout).unwrap(),
        err: String::from_utf8(told.stderr).unwrap(),
    }
}

fn whats_new(yard: &Yard, version: &str) -> Said {
    said(yard, "release/whats-new.sh", &[version])
}

fn in_other_tongues(yard: &Yard, version: &str) -> Said {
    said(yard, "release/whats-new.sh", &[version, "tongues"])
}

fn points<'a>(page: &'a str, mark: &str) -> Vec<&'a str> {
    page.lines().filter(|line| line.starts_with(mark)).collect()
}

fn told_in<'a>(page: &'a str, tongue: &str) -> &'a str {
    let begins = format!("<details><summary>{tongue}</summary>\n\n");
    let rest = page.split_once(&begins).map_or("", |(_, rest)| rest);
    rest.split_once("\n</details>").map_or("", |(told, _)| told)
}

fn of_github(count: usize, letters: usize) -> (String, Vec<String>) {
    let titles: Vec<String> = (1..=count)
        .map(|number| {
            let by = format!(" by @dev in https://github.com/dev/usta/pull/{number}");
            let begins = format!("feat: the door number {number} ");
            let room = letters - "* ".len() - by.len() - begins.len();
            format!("{begins}{}", "x".repeat(room))
        })
        .collect();
    let lines = titles.iter().zip(1..).map(|(title, number)| {
        format!("* {title} by @dev in https://github.com/dev/usta/pull/{number}\n")
    });
    let list = format!(
        "{LIST}\n{}\n\n**Full Changelog**: https://github.com/dev/usta/compare/a...b\n",
        lines.collect::<String>()
    );
    (list, titles)
}

fn read_by_an_usta_that_is_out(page: &str) -> Vec<String> {
    Offer::notes_in(&serde_json::json!({ "body": page }).to_string())
}

fn is_of_another_tongue(line: &str) -> bool {
    line.contains(|letter| ('а'..='я').contains(&letter) || ONLY_KAZAKH.contains(letter))
}

fn as_github_keeps_it(above: &str, list: &str) -> String {
    format!("{above}\n{list}")
}

fn with_the_other_tongues(kept: &str, folds: &str) -> String {
    format!("{}\n\n{}\n", kept.trim_end(), folds.trim_end())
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
                      * Звезда.\n  - Отступ.\n\n\
                      - Дверь.\n- Окно.\n\n## 9.9.8-beta, раньше\n\n- Вещь.\n";
    fs::write(yard.path("CHANGELOG.ru.md"), in_russian).unwrap();
    let headlines = "9.9.9|en|A house\n9.9.9|ru|Дом\n9.9.8|en|Things\n";
    fs::write(yard.path("scripts/release/headlines.txt"), headlines).unwrap();
    fs::write(yard.path("bin/xcrun.ticket"), "").unwrap();
    let page = said(&yard, "release/notes.sh", &["Usta.dmg", "9.9.9"]).out;
    let begins = "<!-- usta en: A house -->\n<!-- usta ru: Дом -->\n\
                  ## A house · Дом\n\nA small release.\n\n- A door.\n- A window.\n\n\
                  Everything that changed is in the";
    assert!(page.starts_with(begins), "{page}");
    assert!(page.find("- A window.") < page.find("Download `Usta.dmg`"));
    assert!(
        !page.contains("<details>") && !page.contains("Дверь"),
        "{page}"
    );

    let below = in_other_tongues(&yard, "9.9.9");
    let folded = "<details><summary>По-русски</summary>\n\nМаленький выпуск.\n\n\
                  + Звезда.\n\n+ Отступ.\n\n+ Дверь.\n+ Окно.\n\n</details>\n\n";
    assert_eq!(below.out, folded, "a tongue that says nothing is left out");
    assert!(
        below
            .err
            .contains("CHANGELOG.kk.md says nothing about 9.9.9")
    );
    let page = whats_new(&yard, "9.9.8").out;
    assert_eq!(points(&page, "- ").len(), 7, "{page}");
    let below = in_other_tongues(&yard, "9.9.8").out;
    assert_eq!(points(told_in(&below, RUSSIAN), "+ "), ["+ Вещь."]);
    assert!(!page.contains("A detail") && !page.contains("A small release"));
    assert_eq!(whats_new(&yard, "9.9").out, "");
    assert_eq!(in_other_tongues(&yard, "9.9").out, "");
}

#[test]
fn the_journal_of_this_version_gives_three_to_seven_lines_without_inner_names() {
    let yard = Yard::with(&[]);
    for (name, journal) in JOURNALS {
        fs::write(yard.path(name), journal).unwrap();
    }
    let version = env!("CARGO_PKG_VERSION");
    let (above, below) = (whats_new(&yard, version), in_other_tongues(&yard, version));
    assert_eq!(above.err, "", "every point stands on the page");
    assert_eq!(below.err, "", "no tongue is silent");
    let english = points(&above.out, "- ");
    assert!((3..=7).contains(&english.len()), "{}", above.out);
    let russian = points(told_in(&below.out, RUSSIAN), "+ ");
    let kazakh = points(told_in(&below.out, KAZAKH), "+ ");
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

fn journals_with_points_of(yard: &Yard, words: usize) {
    let told = |more: &str, things: [&str; 7]| {
        let more = more.repeat(words);
        let points = things.map(|thing| format!("- {thing}{more}.\n"));
        format!("# Journal\n\n## 9.9.9-beta, today\n\n{}", points.concat())
    };
    let english = ["Door", "Window", "Roof", "Stairs", "Floor", "Wall", "Yard"];
    let russian = ["Дверь", "Окно", "Крыша", "Лестница", "Пол", "Стена", "Двор"];
    let kazakh = [
        "Есік",
        "Терезе",
        "Шатыр",
        "Баспалдақ",
        "Еден",
        "Қабырға",
        "Аула",
    ];
    fs::write(yard.path("CHANGELOG.md"), told(" more", english)).unwrap();
    fs::write(yard.path("CHANGELOG.ru.md"), told(" ещё", russian)).unwrap();
    fs::write(yard.path("CHANGELOG.kk.md"), told(" тағы", kazakh)).unwrap();
}

#[test]
fn an_usta_that_is_out_reads_the_list_it_read_before_at_every_length_of_the_page() {
    let yard = Yard::with(&[]);
    let headlines = "9.9.9|en|The screen of your phone\n9.9.9|ru|Экран вашего телефона\n\
                     9.9.9|kk|Телефоныңыздың экраны\n";
    fs::write(yard.path("scripts/release/headlines.txt"), headlines).unwrap();
    let as_it_was = said(&yard, "release/notes.sh", &["Usta.dmg", "9.9.9"]).out;
    assert!(!as_it_was.contains("## "), "{as_it_was}");
    let lists = [(2, 110), (14, LONGEST_LINE_OF_GITHUB)].map(|(count, letters)| {
        let (list, titles) = of_github(count, letters);
        let before = read_by_an_usta_that_is_out(&as_github_keeps_it(&as_it_was, &list));
        let shown = titles.len().min(SHOWN_AT_MOST);
        assert_eq!(before, titles[..shown], "what 0.14.0 showed");
        (list, before)
    });
    let mut lengths = Vec::new();
    for words in (0..=60).step_by(2) {
        journals_with_points_of(&yard, words);
        let above = said(&yard, "release/notes.sh", &["Usta.dmg", "9.9.9"]).out;
        let folds = in_other_tongues(&yard, "9.9.9").out;
        let over = above.chars().count();
        assert!(over <= ABOVE_THE_LIST_AT_MOST, "{over} letters: {above}");
        for (list, before) in &lists {
            let page = with_the_other_tongues(&as_github_keeps_it(&above, list), &folds);
            let letters = page.chars().count();
            assert!(page.find(LIST) < page.find(RUSSIAN), "{page}");
            assert!(page.find(RUSSIAN) < page.find(KAZAKH), "{page}");
            let now = read_by_an_usta_that_is_out(&page);
            assert_eq!(&now, before, "at {letters} letters, {words} words a point");
            assert!(!now.iter().any(|line| is_of_another_tongue(line)));
            lengths.push(letters);
        }
    }
    for from in (2_000..6_000).step_by(250) {
        let walked = lengths.iter().any(|it| (from..from + 250).contains(it));
        assert!(walked, "no page between {from} and {}", from + 250);
    }
}

#[test]
fn the_list_is_whole_wherever_it_begins_under_the_most_the_page_puts_above_it() {
    let (list, titles) = of_github(14, LONGEST_LINE_OF_GITHUB);
    let folds = "<details><summary>По-русски</summary>\n\n+ Дверь.\n\n</details>\n";
    let needed = LIST.len() + 1 + SHOWN_AT_MOST * (LONGEST_LINE_OF_GITHUB + 1);
    assert!(ABOVE_THE_LIST_AT_MOST + 1 + needed <= AN_USTA_THAT_IS_OUT_READS);
    for above in 0..=ABOVE_THE_LIST_AT_MOST {
        let kept = as_github_keeps_it(&"a".repeat(above), &list);
        let read = read_by_an_usta_that_is_out(&with_the_other_tongues(&kept, folds));
        assert_eq!(read, titles[..SHOWN_AT_MOST], "{above} letters above");
    }
    let too_far = "a".repeat(ABOVE_THE_LIST_AT_MOST + LONGEST_LINE_OF_GITHUB);
    let page = with_the_other_tongues(&as_github_keeps_it(&too_far, &list), folds);
    let cut = read_by_an_usta_that_is_out(&page);
    assert_ne!(cut, titles[..SHOWN_AT_MOST], "the bound is a real one");
}

#[test]
fn the_other_tongues_go_below_the_list_once_and_never_undo_a_release() {
    let yard = Yard::with(&[]);
    journals_with_points_of(&yard, 1);
    let (list, titles) = of_github(2, 110);
    let kept = as_github_keeps_it("How to install it.\n", &list);
    fs::write(yard.path("bin/gh.body"), &kept).unwrap();
    said(&yard, "release/tongues.sh", &[TAG]);
    let page = fs::read_to_string(yard.path("bin/gh.page")).unwrap();
    let folds = in_other_tongues(&yard, "9.9.9").out;
    assert!(folds.contains(RUSSIAN) && folds.contains(KAZAKH), "{folds}");
    assert_eq!(page, with_the_other_tongues(&kept, &folds));
    assert_eq!(read_by_an_usta_that_is_out(&page), titles);
    let asked = yard.asked_of_github();
    let edits = || {
        let asked = yard.asked_of_github();
        asked.matches("release edit").count()
    };
    assert!(
        asked.contains(&format!("release edit {TAG} --notes-file ")),
        "{asked}"
    );
    fs::write(yard.path("bin/gh.body"), &page).unwrap();
    let again = said(&yard, "release/tongues.sh", &[TAG]);
    assert!(again.out.contains("already"), "{}", again.out);
    assert_eq!(edits(), 1, "a page that has them is left alone");

    fs::remove_file(yard.path("bin/gh.body")).unwrap();
    fs::write(yard.path("Usta.dmg"), "an image").unwrap();
    fs::write(yard.path("notes.md"), "how to install it").unwrap();
    yard.git(&["tag", "--no-sign", TAG]);
    let manifest = "[workspace.package]\nversion = \"9.9.9\"\n";
    fs::write(yard.path("Cargo.toml"), manifest).unwrap();
    let image = yard.path("Usta.dmg").to_string_lossy().into_owned();
    let told = yard.run("release/upload.sh", &[TAG, &image]);
    assert!(told.status.success(), "{told:?}");
    let refused = String::from_utf8_lossy(&told.stderr).into_owned();
    assert!(
        refused.contains("stays without Russian and Kazakh"),
        "{refused}"
    );
    let asked = yard.asked_of_github();
    let made = asked.find("release create").unwrap();
    let looked = asked.rfind(&format!("release view {TAG} --json body"));
    assert!(looked.is_some_and(|looked| made < looked), "{asked}");
    assert_eq!(edits(), 1);
}
