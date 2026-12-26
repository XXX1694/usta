use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use ade_files::index::Files;
use ade_files::rank::{Ranked, Ranker, Warm};

const PATHS: [&str; 22] = [
    "CHANGELOG.md",
    "Cargo.toml",
    "README.md",
    "android/app/build.gradle",
    "lib/app/main.dart",
    "lib/app/router.dart",
    "lib/basket/basket.dart",
    "lib/basket/basket_page.dart",
    "lib/settle/settle_up.dart",
    "lib/settle/settings.dart",
    "lib/split/percent_field.dart",
    "lib/split/split.dart",
    "lib/split/split_controller.dart",
    "lib/split/split_sheet.dart",
    "lib/widgets/simple_plate.dart",
    "pubspec.yaml",
    "test/app/main_test.dart",
    "test/fixtures/Cargo.toml.orig",
    "test/split/split_test.dart",
    "tool/release.sh",
    "web/index.html",
    "заметки/план.md",
];

fn files(paths: impl IntoIterator<Item = String>) -> Files {
    Files {
        root: PathBuf::from("/work"),
        paths: paths.into_iter().collect(),
        is_cut: false,
    }
}

fn ranked(typed: &str, warm: &Warm) -> Vec<Ranked> {
    let files = files(PATHS.map(str::to_owned));
    let stop = AtomicBool::new(false);
    Ranker::default().rank(&files, typed, warm, 100, &stop)
}

#[test]
fn a_few_letters_bring_the_file_that_was_meant() {
    for (typed, wanted) in [
        ("spl", "lib/split/split.dart"),
        ("split", "lib/split/split.dart"),
        ("splitc", "lib/split/split_controller.dart"),
        ("spcon", "lib/split/split_controller.dart"),
        ("sheet", "lib/split/split_sheet.dart"),
        ("split test", "test/split/split_test.dart"),
        ("main", "lib/app/main.dart"),
        ("main.dart", "lib/app/main.dart"),
        ("maintest", "test/app/main_test.dart"),
        ("cargo", "Cargo.toml"),
        ("cargotoml", "Cargo.toml"),
        ("read", "README.md"),
        ("chlog", "CHANGELOG.md"),
        ("pubs", "pubspec.yaml"),
        ("set", "lib/settle/settings.dart"),
        ("settle", "lib/settle/settle_up.dart"),
        ("basket", "lib/basket/basket.dart"),
        ("baspage", "lib/basket/basket_page.dart"),
        ("perc", "lib/split/percent_field.dart"),
        ("router", "lib/app/router.dart"),
        ("release", "tool/release.sh"),
        ("index", "web/index.html"),
        ("gradle", "android/app/build.gradle"),
        ("app/main", "lib/app/main.dart"),
        ("план", "заметки/план.md"),
        ("ызд", "lib/split/split.dart"),
        ("ьфшт", "lib/app/main.dart"),
        ("gkfy", "заметки/план.md"),
    ] {
        let found = ranked(typed, &Warm::default());
        let first = found.first().map(|first| first.path.as_str());
        let best: Vec<_> = found
            .iter()
            .take(3)
            .map(|it| (&it.path, it.score))
            .collect();
        assert_eq!(first, Some(wanted), "{typed}: {best:?}");
    }
    assert!(ranked("zzz", &Warm::default()).is_empty());
    assert!(ranked("  ", &Warm::default()).is_empty());
}

#[test]
fn letters_that_met_are_told_and_not_those_of_the_other_layout() {
    let found = ranked("spl", &Warm::default());
    let first = &found[0];
    let letters: String = first
        .letters
        .iter()
        .filter_map(|at| first.path.chars().nth(*at as usize))
        .collect();
    assert_eq!(letters, "spl");
    assert!(ranked("ызд", &Warm::default())[0].letters.is_empty());
}

#[test]
fn what_is_at_hand_comes_first_among_the_alike() {
    let sheet = "lib/split/split_sheet.dart".to_owned();
    let touched = Warm {
        touched: [sheet.clone()].into(),
        changed: [sheet.clone()].into(),
        recent: [(sheet.clone(), 0)].into(),
    };
    assert_eq!(ranked("split_s", &touched)[0].path, sheet);
    let others = ranked("main", &touched);
    assert_eq!(
        others[0].path, "lib/app/main.dart",
        "it is not about splits"
    );
}

#[test]
fn a_search_that_nobody_waits_for_stops() {
    let files = files(PATHS.map(str::to_owned));
    let stop = AtomicBool::new(true);
    let found = Ranker::default().rank(&files, "spl", &Warm::default(), 100, &stop);
    assert!(found.is_empty());
}

#[test]
#[ignore = "a speed, measured alone"]
fn sharp_fifty_thousand_paths_are_ranked_in_fifty_milliseconds() {
    let folders = [
        "lib",
        "test",
        "src/widgets",
        "packages/core/lib/src",
        "tool",
    ];
    let paths = (0..50_000).map(|at| {
        let folder = folders[at % folders.len()];
        format!("{folder}/part_{}/some_long_name_{at}.dart", at / 40)
    });
    let files = files(paths);
    let (mut ranker, stop) = (Ranker::default(), AtomicBool::new(false));
    let typed = [
        "s",
        "so",
        "som",
        "some",
        "name",
        "part 12",
        "long_name_4",
        "ызд",
    ];
    let took = typed.map(|typed| {
        let began = Instant::now();
        ranker.rank(&files, typed, &Warm::default(), 100, &stop);
        began.elapsed()
    });
    println!("{took:?}");
    let slowest = took.iter().max().unwrap();
    assert!(slowest.as_millis() < 400, "{took:?} without optimisation");
}
