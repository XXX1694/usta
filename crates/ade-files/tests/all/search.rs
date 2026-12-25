use std::fs;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use ade_files::search::{Ask, AskError, InFile, Overlay, Search, Tally};
use tempfile::TempDir;

use crate::support::is_secret;

fn project(files: &[(&str, &str)]) -> TempDir {
    let room = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let path = room.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    room
}

fn found_over(root: &Path, ask: &Ask, over: &Overlay) -> (Vec<InFile>, Tally) {
    let found = Mutex::new(Vec::new());
    let search = Search::new(root, ask).unwrap();
    let stop = AtomicBool::new(false);
    let tally = search.run(over, is_secret, &stop, |file| {
        found.lock().unwrap().push(file);
    });
    let mut found = found.into_inner().unwrap();
    found.sort_by(|one, other| one.path.cmp(&other.path));
    (found, tally)
}

fn told(root: &Path, ask: &Ask) -> Vec<String> {
    let (found, _) = found_over(root, ask, &Overlay::new());
    let lines = found.iter().flat_map(|file| {
        file.hits.iter().map(|hit| {
            let words = hit.lit.iter().map(|lit| &hit.shown[lit.clone()]);
            let words: Vec<&str> = words.collect();
            format!("{}:{} {}", file.path, hit.line, words.join("|"))
        })
    });
    lines.collect()
}

fn ask(words: &str) -> Ask {
    Ask {
        words: words.to_owned(),
        ..Ask::default()
    }
}

fn shop() -> TempDir {
    project(&[
        (".gitignore", "build\n"),
        (".env", "TOTAL=1\n"),
        ("build/total.js", "total\n"),
        (
            "lib/total.dart",
            "final total = 1;\n\nTotal totals(total) {}\r\n",
        ),
        ("lib/корзина.dart", "// Итого: total\nfinal цена = 2;\n"),
        ("test/total_test.dart", "expect(total, 1);\n"),
        ("picture.bin", "total\0\u{1}total\n"),
    ])
}

#[test]
fn a_word_is_found_where_git_looks_and_nowhere_else() {
    let room = shop();
    let everywhere = [
        "lib/total.dart:1 total",
        "lib/total.dart:3 Total|total|total",
        "lib/корзина.dart:1 total",
        "test/total_test.dart:1 total",
    ];
    assert_eq!(told(room.path(), &ask("total")), everywhere);
    let kept = Ask {
        is_case_kept: true,
        is_whole_word: true,
        ..ask("total")
    };
    let whole = told(room.path(), &kept);
    assert_eq!(
        whole[1], "lib/total.dart:3 total",
        "neither Total nor totals"
    );
    assert_eq!(told(room.path(), &ask("ЦЕНА")), ["lib/корзина.dart:2 цена"]);
    let with_ignored = Ask {
        with_ignored: true,
        ..ask("total")
    };
    let all = told(room.path(), &with_ignored);
    assert!(
        all.contains(&"build/total.js:1 total".to_owned()),
        "{all:?}"
    );
    assert!(all.iter().all(|line| !line.starts_with(".env")), "{all:?}");
}

#[test]
fn an_expression_and_the_files_it_is_looked_for_in() {
    let room = shop();
    let expression = Ask {
        is_an_expression: true,
        only_in: vec!["lib/**".to_owned()],
        ..ask(r"final \w+ =")
    };
    let found = told(room.path(), &expression);
    let wanted = [
        "lib/total.dart:1 final total =",
        "lib/корзина.dart:2 final цена =",
    ];
    assert_eq!(found, wanted);
    let except = Ask {
        except: vec!["lib/**".to_owned()],
        ..ask("total")
    };
    assert_eq!(told(room.path(), &except), ["test/total_test.dart:1 total"]);
    let dots = ask("total(");
    assert_eq!(told(room.path(), &dots), Vec::<String>::new());
    for (broken, wanted) in [
        (ask(""), AskError::Nothing),
        (
            Ask {
                is_an_expression: true,
                ..ask("(total")
            },
            AskError::Expression,
        ),
        (
            Ask {
                only_in: vec!["{lib".to_owned()],
                ..ask("total")
            },
            AskError::Files,
        ),
    ] {
        let refused = Search::new(room.path(), &broken).err();
        assert_eq!(refused, Some(wanted), "{broken:?}");
    }
}

#[test]
fn what_is_on_the_screen_counts_and_not_what_is_on_the_disk() {
    let room = shop();
    let path = room.path().join("lib/total.dart");
    let over = Overlay::from([(path, "nothing\nbasket\n".into())]);
    let (found, _) = found_over(room.path(), &ask("total"), &over);
    assert!(found.iter().all(|file| file.path != "lib/total.dart"));
    let (found, tally) = found_over(room.path(), &ask("basket"), &over);
    assert_eq!(
        (found[0].path.as_str(), found[0].hits[0].line),
        ("lib/total.dart", 2)
    );
    assert_eq!((tally.files, tally.hits, tally.is_cut), (1, 1, false));
}

#[test]
fn a_long_line_is_shown_around_the_word() {
    let long = format!("    {}total{}\n", "a".repeat(5_000), "ж".repeat(5_000));
    let room = project(&[("one.js", &long)]);
    let (found, _) = found_over(room.path(), &ask("total"), &Overlay::new());
    let hit = &found[0].hits[0];
    assert!(hit.shown.len() <= 400, "{}", hit.shown.len());
    assert_eq!(&hit.shown[hit.lit[0].clone()], "total");
    let place = hit.places[0].clone();
    assert_eq!((place.start, place.end), (5_004, 5_009), "that of the line");
}

#[test]
fn a_word_that_is_everywhere_is_cut_and_a_stopped_search_ends() {
    let many = "total total\n".repeat(8_000);
    let room = project(&[("one.txt", &many), ("two.txt", &many)]);
    let (_, tally) = found_over(room.path(), &ask("total"), &Overlay::new());
    assert!(tally.is_cut && tally.hits >= 10_000, "{tally:?}");
    let search = Search::new(room.path(), &ask("total")).unwrap();
    let stop = AtomicBool::new(true);
    let tally = search.run(&Overlay::new(), is_secret, &stop, |_| {});
    assert_eq!(tally, Tally::default());
}

#[test]
fn the_places_of_one_text_and_what_stands_instead() {
    let text = "total = 1;\nTotal = 2;\nцена(total)\n";
    let expression = Ask {
        is_an_expression: true,
        ..ask(r"(\w+) = (\d)")
    };
    let search = Search::new(Path::new(""), &expression).unwrap();
    let places = search.places(text);
    let found: Vec<&str> = places.iter().map(|place| &text[place.clone()]).collect();
    assert_eq!(found, ["total = 1", "Total = 2"]);
    let instead = |at: usize| search.instead(text, &places[at], "$2 = ${1}s");
    assert_eq!(
        (instead(0), instead(1)),
        ("1 = totals".into(), "2 = Totals".into())
    );
    let plain = Search::new(Path::new(""), &ask("total")).unwrap();
    assert_eq!(plain.places(text).len(), 3);
    assert_eq!(plain.instead(text, &plain.places(text)[0], "$1"), "$1");
}

#[test]
fn chosen_lines_are_replaced_only_if_they_are_still_there() {
    let ask = Ask {
        words: r"(\w+)_id".into(),
        is_an_expression: true,
        ..Ask::default()
    };
    let search = Search::new(Path::new(""), &ask).unwrap();
    let text = "shop_id, trip_id\n\u{43d}\u{43e} shop_id\nshop_id\n";
    let hits = search.in_text(text);
    let edits = search.edits(text, &hits[..2], "id_of_$1").unwrap();
    let now = edits.apply(text).unwrap();
    assert_eq!(
        now,
        "id_of_shop, id_of_trip\n\u{43d}\u{43e} id_of_shop\nshop_id\n"
    );
    let moved = format!("\n{text}");
    assert_eq!(search.edits(&moved, &hits[..2], ""), None);
    let none = search.edits(text, &[], "").unwrap();
    assert!(none.is_empty());
}
