use ade_git::{ChangeKind, DiffLine, FileDiff, Hunk, LineKind};
use ade_words::{Tongue, here};

use super::{first_hidden, story};

#[test]
fn what_is_not_shown_begins_at_a_line_of_the_new_text() {
    let line = |kind, old_line, new_line| DiffLine {
        kind,
        old_line,
        new_line,
        text: String::new(),
        missing_newline: false,
    };
    let lines = vec![
        line(LineKind::Context, Some(4), Some(4)),
        line(LineKind::Removed, Some(5), None),
        line(LineKind::Added, None, Some(5)),
    ];
    let hunks = [Hunk {
        old_start: 4,
        old_len: 2,
        new_start: 4,
        new_len: 2,
        section: None,
        lines,
    }];
    assert_eq!(first_hidden(&hunks, 0), Some(4));
    assert_eq!(first_hidden(&hunks, 1), Some(5));
    assert_eq!(first_hidden(&hunks, 3), None);
}

fn added() -> FileDiff {
    FileDiff {
        path: "away.txt".to_owned(),
        old_path: None,
        kind: ChangeKind::Added,
        staged: false,
        added: 0,
        removed: 0,
        binary: false,
        too_large: false,
        not_here: false,
        stamp: None,
        hunks: Vec::new(),
    }
}

#[test]
fn a_file_that_was_not_downloaded_says_so_and_not_that_it_is_empty() {
    let _here = here(Tongue::English);
    let away = FileDiff {
        not_here: true,
        ..added()
    };
    assert_eq!(
        story(&away).as_deref(),
        Some("Its content in git is not downloaded to this Mac")
    );
    assert_eq!(story(&added()).as_deref(), Some("New file, empty"));
    let moved = FileDiff {
        kind: ChangeKind::Renamed,
        old_path: Some("still.txt".to_owned()),
        ..away.clone()
    };
    assert_eq!(
        story(&moved).as_deref(),
        Some("Moved from still.txt · Its content in git is not downloaded to this Mac")
    );
    let _here = here(Tongue::Russian);
    let told = story(&away).unwrap_or_default();
    assert!(told.starts_with("Содержимое из git"), "{told}");
}
