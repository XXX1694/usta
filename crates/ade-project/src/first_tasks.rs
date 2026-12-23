use std::fs;
use std::path::Path;

const EXPLAIN: &str =
    "Explain this project: what it does, how it is built and where to start reading.";
const FIX: &str = "Find one small bug, fix it and show me the change.";
const RUN_THE_APP: &str = "Run the app and tell me what its first screen shows.";
const OPEN_THE_SITE: &str = "Open the site in the browser and tell me what does not work.";
const RUN_THE_TESTS: &str = "Run the tests and fix the first one that fails.";
const READ_THE_NOTES: &str = "List what is unfinished here and suggest what to do first.";
const FROM_NOTHING: [&str; 3] = [
    "Make a web page with a to-do list and show it to me.",
    "Ask me what I want to build, then set the project up.",
    "Write a script that renames photos by the date they were taken.",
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
        return FROM_NOTHING;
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
    [EXPLAIN, second, FIX]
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
    .any(|task| *task == text)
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
                [EXPLAIN, wanted, FIX],
                "{stack:?}"
            );
            assert!(first_tasks(stack, false).into_iter().all(is_first_task));
        }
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
        assert_eq!(first_tasks(None, true), FROM_NOTHING);
        assert!(FROM_NOTHING.into_iter().all(is_first_task));
        assert!(!is_first_task(""));
        fs::write(folder.path().join("notes.txt"), "").unwrap();
        assert!(!is_empty(folder.path()));
        assert!(!is_empty(&folder.path().join("gone")));
    }
}
