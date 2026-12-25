use std::fs;
use std::path::Path;

use ade_words::{self as say, Tongue, said_in};

type Task = fn() -> &'static str;

const EXPLAIN: Task = say::first::explain;
const FIX: Task = say::first::fix;
const RUN_THE_APP: Task = say::first::run_the_app;
const OPEN_THE_SITE: Task = say::first::open_the_site;
const RUN_THE_TESTS: Task = say::first::run_the_tests;
const READ_THE_NOTES: Task = say::first::read_the_notes;
const FROM_NOTHING: [Task; 3] = [
    say::first::make_a_page,
    say::first::ask_me,
    say::first::write_a_script,
];
const APPS: [&str; 7] = [
    "Flutter",
    "Xcode",
    "Swift",
    "Android",
    "Gradle",
    "Expo",
    "React Native",
];
const SITES: [&str; 9] = [
    "Next.js",
    "Nuxt",
    "SvelteKit",
    "Angular",
    "Astro",
    "Vue",
    "Svelte",
    "React",
    "Vite",
];
const HIDDEN: char = '.';

pub fn first_tasks(stack: Option<&str>, empty: bool) -> [&'static str; 3] {
    if empty {
        return FROM_NOTHING.map(|task| task());
    }
    let parts: Vec<&str> = stack
        .into_iter()
        .flat_map(|stack| stack.split(" + "))
        .collect();
    let has = |labels: &[&str]| parts.iter().any(|part| labels.contains(part));
    let second = if has(&APPS) {
        RUN_THE_APP
    } else if has(&SITES) {
        OPEN_THE_SITE
    } else if parts.is_empty() {
        READ_THE_NOTES
    } else {
        RUN_THE_TESTS
    };
    [EXPLAIN(), second(), FIX()]
}

pub fn is_first_task(text: &str) -> bool {
    let text = text.trim();
    [
        EXPLAIN,
        FIX,
        RUN_THE_APP,
        OPEN_THE_SITE,
        RUN_THE_TESTS,
        READ_THE_NOTES,
    ]
    .iter()
    .chain(&FROM_NOTHING)
    .any(|task| {
        let mut tongues = Tongue::ALL.into_iter();
        tongues.any(|tongue| said_in(tongue, *task) == text)
    })
}

pub fn is_empty(root: &Path) -> bool {
    fs::read_dir(root).is_ok_and(|entries| {
        entries
            .flatten()
            .all(|entry| entry.file_name().to_string_lossy().starts_with(HIDDEN))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stack_labels;

    #[test]
    fn the_second_task_fits_the_stack() {
        for (stack, wanted) in [
            (Some("Flutter + Rust"), RUN_THE_APP),
            (Some("Xcode"), RUN_THE_APP),
            (Some("Next.js + NestJS"), OPEN_THE_SITE),
            (Some("React"), OPEN_THE_SITE),
            (Some("React Native"), RUN_THE_APP),
            (Some("Rust"), RUN_THE_TESTS),
            (Some("Django"), RUN_THE_TESTS),
            (None, READ_THE_NOTES),
        ] {
            assert_eq!(
                first_tasks(stack, false),
                [EXPLAIN(), wanted(), FIX()],
                "{stack:?}"
            );
            assert!(first_tasks(stack, false).into_iter().all(is_first_task));
        }
    }

    #[test]
    fn a_first_task_is_known_in_whatever_tongue_it_was_offered() {
        let offered = said_in(Tongue::Russian, || first_tasks(None, false));
        assert_ne!(offered, first_tasks(None, false));
        assert!(offered.into_iter().all(is_first_task));
    }

    #[test]
    fn every_name_here_is_a_stack_that_is_detected() {
        let known = stack_labels();
        for label in APPS.iter().chain(&SITES) {
            assert!(known.contains(label), "{label}");
        }
    }

    #[test]
    fn an_empty_folder_gets_tasks_that_start_from_nothing() {
        let folder = tempfile::tempdir().unwrap();
        assert!(is_empty(folder.path()));
        fs::create_dir(folder.path().join(".git")).unwrap();
        fs::write(folder.path().join(".DS_Store"), "").unwrap();
        assert!(is_empty(folder.path()));
        let tasks = first_tasks(None, true);
        assert_eq!(tasks, FROM_NOTHING.map(|task| task()));
        assert!(tasks.into_iter().all(is_first_task));
        assert!(!is_first_task(""));
        fs::write(folder.path().join("notes.txt"), "").unwrap();
        assert!(!is_empty(folder.path()));
        assert!(!is_empty(&folder.path().join("gone")));
    }
}
