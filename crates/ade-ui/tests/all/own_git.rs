use std::fs;
use std::path::Path;

use crate::source::{self, Kind, Token, told};

const HELPER: &str = "tests/all/support/repo.rs";
const WITH_THE_KEYS_OF_THE_PERSON: &str = "tests/all/live_pr.rs";

fn runs_git(rest: &[Token]) -> bool {
    if !told(rest, &["Command", ":", ":", "new", "("]) {
        return false;
    }
    rest.get(5).is_some_and(|program| match program.kind {
        Kind::Text => program.text == "git" || program.text.ends_with("/git"),
        _ => program.is("GIT"),
    })
}

#[test]
fn a_test_of_the_window_runs_git_through_the_helper_only() {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    for folder in ["src", "tests"] {
        for path in source::files(&own.join(folder)) {
            let file = path.strip_prefix(own).unwrap().display().to_string();
            if file == HELPER || file == WITH_THE_KEYS_OF_THE_PERSON {
                continue;
            }
            let tokens = source::tokens(&fs::read_to_string(&path).unwrap_or_default());
            let lines = (0..tokens.len()).filter(|at| runs_git(&tokens[*at..]));
            found.extend(lines.map(|at| format!("{file}:{}", tokens[at].line)));
        }
    }
    assert!(
        found.is_empty(),
        "run git through {HELPER} or through ade-git, they keep the configuration of the person out: {found:?}"
    );
    let sees = |text: &str| {
        let tokens = source::tokens(text);
        (0..tokens.len()).any(|at| runs_git(&tokens[at..]))
    };
    assert!(sees("Command::new(\"git\")"));
    assert!(sees("Command::new(GIT)"));
    assert!(sees("std::process::Command::new(\"/usr/bin/git\")"));
    assert!(!sees("Command::new(\"gh\")"));
}
