use std::fs;

use crate::support;
use crate::support::Repo;
use ade_git::{ChangeKind, DiffLine, FileDiff, LineKind, changes, committed_bytes};

fn only(repo: &Repo) -> FileDiff {
    let mut found = changes(&repo.root).unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    found.remove(0)
}

fn git_headers(repo: &Repo, path: &str) -> Vec<String> {
    repo.git(&["diff", "--unified=3", "HEAD", "--", path])
        .lines()
        .filter(|line| line.starts_with("@@"))
        .map(|line| {
            let end = line[2..].find("@@").unwrap() + 4;
            line[..end].to_owned()
        })
        .collect()
}

fn headers(file: &FileDiff) -> Vec<String> {
    file.hunks.iter().map(|hunk| hunk.header()).collect()
}

fn changed(file: &FileDiff) -> Vec<&DiffLine> {
    file.hunks
        .iter()
        .flat_map(|hunk| &hunk.lines)
        .filter(|line| line.kind != LineKind::Context)
        .collect()
}

#[test]
fn a_modified_file_has_numbered_lines_and_counts() {
    let repo = Repo::new();
    let original = support::lines(30);
    repo.write("story.txt", &original);
    repo.commit_all("story");
    let edited = support::replace_line(&original, 4, "line four");
    let edited = support::replace_line(&edited, 22, "line twenty-two\nand one more");
    repo.write("story.txt", &edited);

    let file = only(&repo);

    assert_eq!(file.path, "story.txt");
    assert_eq!(file.kind, ChangeKind::Modified);
    assert!(!file.staged && !file.binary && !file.too_large);
    assert_eq!((file.added, file.removed), (3, 2));
    assert_eq!(headers(&file), ["@@ -1,7 +1,7 @@", "@@ -19,7 +19,8 @@"]);
    assert_eq!(headers(&file), git_headers(&repo, "story.txt"));
    let first = &file.hunks[0];
    assert_eq!(
        (
            first.old_start,
            first.old_len,
            first.new_start,
            first.new_len
        ),
        (1, 7, 1, 7)
    );
    assert_eq!(first.lines.len(), 8);
    assert_eq!(
        first.lines[0],
        DiffLine {
            kind: LineKind::Context,
            old_line: Some(1),
            new_line: Some(1),
            text: "line 1".to_owned(),
            missing_newline: false,
        }
    );
    let touched: Vec<_> = changed(&file)
        .into_iter()
        .map(|line| (line.kind, line.old_line, line.new_line, line.text.as_str()))
        .collect();
    assert_eq!(
        touched,
        [
            (LineKind::Removed, Some(4), None, "line 4"),
            (LineKind::Added, None, Some(4), "line four"),
            (LineKind::Removed, Some(22), None, "line 22"),
            (LineKind::Added, None, Some(22), "line twenty-two"),
            (LineKind::Added, None, Some(23), "and one more"),
        ]
    );
    let last = file.hunks[1].lines.last().unwrap();
    assert_eq!((last.old_line, last.new_line), (Some(25), Some(26)));
}

#[test]
fn a_hunk_knows_the_function_it_is_in() {
    let repo = Repo::new();
    let body = |name: &str| {
        let steps: String = (1..=12)
            .map(|step| format!("    {name}_step_{step}();\n"))
            .collect();
        format!("fn {name}() {{\n{steps}}}\n")
    };
    let original = format!("use std::fs;\n\n{}\n{}", body("first"), body("second"));
    repo.write("steps.rs", &original);
    repo.commit_all("steps");
    let edited = support::replace_line(&original, 1, "use std::io;");
    let edited = support::replace_line(&edited, 28, "    changed();");
    repo.write("steps.rs", &edited);

    let file = only(&repo);

    let sections: Vec<_> = file
        .hunks
        .iter()
        .map(|hunk| hunk.section.as_deref())
        .collect();
    assert_eq!(sections, [None, Some("fn second() {")]);
}

#[test]
fn single_line_hunks_are_written_the_way_git_writes_them() {
    let repo = Repo::new();
    repo.write("one.txt", "only\n");
    repo.write("grow.txt", "a\nb\n");
    repo.commit_all("small");
    repo.write("one.txt", "changed\n");
    repo.write("grow.txt", "a\nb\nc\n");

    let found = changes(&repo.root).unwrap();

    assert_eq!(headers(&found[0]), ["@@ -1,2 +1,3 @@"]);
    assert_eq!(headers(&found[1]), ["@@ -1 +1 @@"]);
    assert_eq!(headers(&found[0]), git_headers(&repo, "grow.txt"));
    assert_eq!(headers(&found[1]), git_headers(&repo, "one.txt"));
}

#[test]
fn new_files_are_added_in_full_whether_staged_or_not() {
    let repo = Repo::new();
    repo.write("untracked.txt", "a\nb\nc\n");
    repo.write("staged.txt", "x\n");
    repo.git(&["add", "staged.txt"]);

    let found = changes(&repo.root).unwrap();

    assert_eq!(found.len(), 2);
    let (staged, untracked) = (&found[0], &found[1]);
    assert_eq!(
        (staged.path.as_str(), staged.kind),
        ("staged.txt", ChangeKind::Added)
    );
    assert!(staged.staged);
    assert_eq!(headers(staged), ["@@ -0,0 +1 @@"]);
    assert_eq!(untracked.kind, ChangeKind::Untracked);
    assert!(!untracked.staged);
    assert_eq!((untracked.added, untracked.removed), (3, 0));
    assert_eq!(headers(untracked), ["@@ -0,0 +1,3 @@"]);
    let numbers: Vec<_> = untracked.hunks[0]
        .lines
        .iter()
        .map(|line| (line.kind, line.old_line, line.new_line))
        .collect();
    assert_eq!(
        numbers,
        [
            (LineKind::Added, None, Some(1)),
            (LineKind::Added, None, Some(2)),
            (LineKind::Added, None, Some(3)),
        ]
    );
}

#[test]
fn a_deleted_file_is_removed_in_full() {
    let repo = Repo::new();
    repo.write("doomed.txt", "a\nb\nc\n");
    repo.commit_all("doomed");
    fs::remove_file(repo.path("doomed.txt")).unwrap();

    let file = only(&repo);

    assert_eq!(file.kind, ChangeKind::Deleted);
    assert_eq!((file.added, file.removed), (0, 3));
    assert_eq!(headers(&file), ["@@ -1,3 +0,0 @@"]);
    assert_eq!(headers(&file), git_headers(&repo, "doomed.txt"));
    assert!(
        file.hunks[0]
            .lines
            .iter()
            .all(|line| line.kind == LineKind::Removed)
    );
}

#[test]
fn a_missing_final_newline_is_marked_on_the_last_line() {
    let repo = Repo::new();
    repo.write("open.txt", "a\nb");
    repo.write("closed.txt", "a\nb\n");
    repo.commit_all("endings");
    repo.write("open.txt", "a\nb\n");
    repo.write("closed.txt", "a\nb\nc");

    let found = changes(&repo.root).unwrap();

    let closed: Vec<_> = changed(&found[0])
        .into_iter()
        .map(|line| (line.kind, line.text.as_str(), line.missing_newline))
        .collect();
    assert_eq!(closed, [(LineKind::Added, "c", true)]);
    let open: Vec<_> = changed(&found[1])
        .into_iter()
        .map(|line| (line.kind, line.text.as_str(), line.missing_newline))
        .collect();
    assert_eq!(
        open,
        [
            (LineKind::Removed, "b", true),
            (LineKind::Added, "b", false)
        ]
    );
}

#[test]
fn carriage_returns_stay_at_the_end_of_the_text() {
    let repo = Repo::new();
    repo.write("dos.txt", "one\r\ntwo\r\nthree\r\n");
    repo.commit_all("dos");
    repo.write("dos.txt", "one\r\nzwei\r\nthree\r\n");

    let file = only(&repo);

    let texts: Vec<_> = file.hunks[0]
        .lines
        .iter()
        .map(|line| (line.kind, line.text.as_str()))
        .collect();
    assert_eq!(
        texts,
        [
            (LineKind::Context, "one\r"),
            (LineKind::Removed, "two\r"),
            (LineKind::Added, "zwei\r"),
            (LineKind::Context, "three\r"),
        ]
    );
    assert_eq!((file.added, file.removed), (1, 1));
}

#[test]
fn binary_and_oversized_files_carry_no_hunks() {
    let repo = Repo::new();
    support::write(
        &repo.root,
        "image.bin",
        &[0x89, b'P', b'N', b'G', 0, 1, 2, 3],
    );
    repo.write("large.txt", &"0123456789abcdef\n".repeat(70_000));
    repo.write("latin1.txt", "plain\n");
    repo.commit_all("assets");
    support::write(
        &repo.root,
        "image.bin",
        &[0x89, b'P', b'N', b'G', 0, 9, 9, 9],
    );
    repo.write("large.txt", &"fedcba9876543210\n".repeat(70_000));
    support::write(&repo.root, "latin1.txt", &[b'c', b'a', b'f', 0xe9, b'\n']);

    let found = changes(&repo.root).unwrap();

    let (image, large, latin1) = (&found[0], &found[1], &found[2]);
    assert!(image.binary && !image.too_large);
    assert!(large.too_large && !large.binary);
    assert!(latin1.binary);
    for file in &found {
        assert_eq!(file.kind, ChangeKind::Modified);
        assert!(file.hunks.is_empty());
        assert_eq!((file.added, file.removed), (0, 0));
    }
}

#[test]
fn every_file_is_added_before_the_first_commit() {
    let repo = Repo::empty();
    repo.write("b.txt", "b\n");
    repo.write("a.txt", "a\n");
    repo.git(&["add", "a.txt"]);

    let found = changes(&repo.root).unwrap();

    let kinds: Vec<_> = found
        .iter()
        .map(|file| (file.path.as_str(), file.kind, file.staged, file.added))
        .collect();
    assert_eq!(
        kinds,
        [
            ("a.txt", ChangeKind::Added, true, 1),
            ("b.txt", ChangeKind::Untracked, false, 1),
        ]
    );
}

#[test]
fn staged_and_unstaged_edits_form_one_diff_against_the_last_commit() {
    let repo = Repo::new();
    let original = support::lines(12);
    repo.write("mixed.txt", &original);
    repo.write("ready.txt", "old\n");
    repo.write("was.txt", &support::lines(8));
    repo.commit_all("base");
    repo.write(
        "mixed.txt",
        &support::replace_line(&original, 2, "staged edit"),
    );
    repo.git(&["add", "mixed.txt"]);
    let twice = support::replace_line(&repo.read("mixed.txt"), 11, "later edit");
    repo.write("mixed.txt", &twice);
    repo.write("ready.txt", "new\n");
    repo.git(&["add", "ready.txt"]);
    repo.git(&["mv", "was.txt", "now.txt"]);

    let found = changes(&repo.root).unwrap();

    let summary: Vec<_> = found
        .iter()
        .map(|file| {
            (
                file.path.as_str(),
                file.kind,
                file.staged,
                file.added,
                file.removed,
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            ("mixed.txt", ChangeKind::Modified, false, 2, 2),
            ("now.txt", ChangeKind::Renamed, true, 0, 0),
            ("ready.txt", ChangeKind::Modified, true, 1, 1),
        ]
    );
    assert_eq!(found[1].old_path.as_deref(), Some("was.txt"));
    assert_eq!(headers(&found[0]), git_headers(&repo, "mixed.txt"));
}

#[test]
fn the_earlier_bytes_of_a_file_are_read_from_the_last_commit() {
    let repo = Repo::new();
    fs::write(repo.root.join("a.png"), b"\0first").unwrap();
    repo.commit_all("a picture");
    fs::write(repo.root.join("a.png"), b"\0second").unwrap();
    let read = |path: &str, at_most: u64| committed_bytes(&repo.root, path, at_most).unwrap();
    assert_eq!(read("a.png", 100).as_deref(), Some(&b"\0first"[..]));
    assert_eq!(read("a.png", 3), None, "too large to look at");
    assert_eq!(read("none.png", 100), None);
}
