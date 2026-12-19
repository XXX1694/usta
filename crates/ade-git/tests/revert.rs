#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;
use std::path::Path;

use ade_git::{ChangeKind, FileDiff, GitError, changes, discard_file, revert_hunk, snapshot};
use support::Repo;

fn diff_of(repo: &Repo, path: &str) -> FileDiff {
    changes(&repo.root)
        .unwrap()
        .into_iter()
        .find(|file| file.path == path)
        .unwrap()
}

fn reapply(root: &Path, backup: &Path) {
    support::git(
        root,
        &["apply", "--whitespace=nowarn", backup.to_str().unwrap()],
    );
}

fn backups(git_dir: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(git_dir.join("usta/reverted")) else {
        return Vec::new();
    };
    entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect()
}

fn two_hunk_edit(repo: &Repo) -> (String, String) {
    let original = support::lines(30);
    repo.write("story.txt", &original);
    repo.commit_all("story");
    let edited = support::replace_line(&original, 4, "line four");
    let edited = support::replace_line(&edited, 22, "line twenty-two");
    repo.write("story.txt", &edited);
    (original, edited)
}

#[test]
fn reverting_one_hunk_leaves_the_other_and_keeps_a_patch_that_brings_it_back() {
    let repo = Repo::new();
    let (original, edited) = two_hunk_edit(&repo);
    let file = diff_of(&repo, "story.txt");
    assert_eq!(file.hunks.len(), 2);

    let reverted = revert_hunk(&repo.root, &file, 0).unwrap();

    assert_eq!(
        repo.read("story.txt"),
        support::replace_line(&original, 22, "line twenty-two")
    );
    assert_eq!(diff_of(&repo, "story.txt").hunks, [file.hunks[1].clone()]);
    assert!(reverted.backup.starts_with(repo.path(".git/usta/reverted")));
    let name = reverted.backup.file_name().unwrap().to_str().unwrap();
    assert!(name.ends_with("Z-1.patch") && name.len() == "20261220T101112Z-1.patch".len());
    let patch = fs::read_to_string(&reverted.backup).unwrap();
    assert!(patch.starts_with("--- a/story.txt\n+++ b/story.txt\n@@ -1,7 +1,7 @@\n"));

    reapply(&repo.root, &reverted.backup);

    assert_eq!(repo.read("story.txt"), edited);
}

#[test]
fn reverting_the_last_hunk_of_two_keeps_line_numbers_right() {
    let repo = Repo::new();
    let (original, _) = two_hunk_edit(&repo);
    let grown = repo
        .read("story.txt")
        .replacen("line 1\n", "line 1\nextra a\nextra b\n", 1);
    repo.write("story.txt", &grown);
    let file = diff_of(&repo, "story.txt");
    assert_eq!(file.hunks.len(), 2);

    let first = revert_hunk(&repo.root, &file, 1).unwrap();
    let rest = diff_of(&repo, "story.txt");
    let second = revert_hunk(&repo.root, &rest, 0).unwrap();

    assert_eq!(repo.read("story.txt"), original);
    assert!(snapshot(&repo.root).unwrap().is_clean());
    assert_ne!(first.backup, second.backup);
    assert_eq!(backups(&repo.path(".git")).len(), 2);
}

#[test]
fn a_hunk_that_no_longer_matches_is_refused_and_nothing_changes() {
    let repo = Repo::new();
    two_hunk_edit(&repo);
    let file = diff_of(&repo, "story.txt");
    let moved_on = support::replace_line(&repo.read("story.txt"), 4, "line four, rewritten");
    repo.write("story.txt", &moved_on);

    assert!(matches!(
        revert_hunk(&repo.root, &file, 0),
        Err(GitError::Stale)
    ));
    assert!(matches!(
        revert_hunk(&repo.root, &file, 7),
        Err(GitError::Stale)
    ));
    assert!(matches!(
        discard_file(&repo.root, &file),
        Err(GitError::Stale)
    ));

    assert_eq!(repo.read("story.txt"), moved_on);
    assert!(backups(&repo.path(".git")).is_empty());
    revert_hunk(&repo.root, &file, 1).unwrap();
    assert_eq!(diff_of(&repo, "story.txt").hunks.len(), 1);
}

#[test]
fn reverting_a_new_file_removes_it_and_keeps_its_content() {
    let repo = Repo::new();
    repo.write("draft/untracked.txt", "one\ntwo");
    repo.write("staged.txt", "three\n");
    repo.git(&["add", "staged.txt"]);
    let untracked = diff_of(&repo, "draft/untracked.txt");
    let staged = diff_of(&repo, "staged.txt");
    assert_eq!(
        (untracked.kind, staged.kind),
        (ChangeKind::Untracked, ChangeKind::Added)
    );

    let first = revert_hunk(&repo.root, &untracked, 0).unwrap();
    let second = revert_hunk(&repo.root, &staged, 0).unwrap();

    assert!(!repo.path("draft/untracked.txt").exists());
    assert!(!repo.path("staged.txt").exists());
    assert!(snapshot(&repo.root).unwrap().is_clean());

    reapply(&repo.root, &first.backup);
    reapply(&repo.root, &second.backup);

    assert_eq!(repo.read("draft/untracked.txt"), "one\ntwo");
    assert_eq!(repo.read("staged.txt"), "three\n");
}

#[test]
fn reverting_a_deleted_file_restores_it_from_the_last_commit() {
    let repo = Repo::new();
    repo.write("plain.txt", "kept\ncontent\n");
    repo.write("indexed.txt", "also kept\n");
    repo.commit_all("files");
    fs::remove_file(repo.path("plain.txt")).unwrap();
    repo.git(&["rm", "--quiet", "indexed.txt"]);
    let plain = diff_of(&repo, "plain.txt");
    let indexed = diff_of(&repo, "indexed.txt");
    assert_eq!(
        (plain.kind, indexed.kind),
        (ChangeKind::Deleted, ChangeKind::Deleted)
    );

    let reverted = revert_hunk(&repo.root, &plain, 0).unwrap();
    discard_file(&repo.root, &indexed).unwrap();

    assert_eq!(repo.read("plain.txt"), "kept\ncontent\n");
    assert_eq!(repo.read("indexed.txt"), "also kept\n");
    assert!(snapshot(&repo.root).unwrap().is_clean());

    reapply(&repo.root, &reverted.backup);
    assert!(!repo.path("plain.txt").exists());
}

#[test]
fn discarding_a_file_drops_staged_and_unstaged_edits_together() {
    let repo = Repo::new();
    let (original, _) = two_hunk_edit(&repo);
    repo.git(&["add", "story.txt"]);
    let again = support::replace_line(&repo.read("story.txt"), 28, "line twenty-eight");
    repo.write("story.txt", &again);
    let file = diff_of(&repo, "story.txt");
    assert_eq!(file.hunks.len(), 2);

    let reverted = discard_file(&repo.root, &file).unwrap();

    assert_eq!(repo.read("story.txt"), original);
    assert!(snapshot(&repo.root).unwrap().is_clean());

    reapply(&repo.root, &reverted.backup);
    assert_eq!(repo.read("story.txt"), again);
}

#[test]
fn a_fully_staged_file_stays_fully_staged_after_a_hunk_is_reverted() {
    let repo = Repo::new();
    two_hunk_edit(&repo);
    repo.git(&["add", "story.txt"]);
    let file = diff_of(&repo, "story.txt");
    assert!(file.staged);

    revert_hunk(&repo.root, &file, 0).unwrap();

    let after = diff_of(&repo, "story.txt");
    assert!(after.staged);
    assert_eq!(after.hunks, [file.hunks[1].clone()]);
    assert_eq!(repo.git(&["diff", "--name-only"]), "");
}

#[test]
fn line_endings_and_missing_newlines_survive_a_revert() {
    let repo = Repo::new();
    let dos = "one\r\ntwo\r\nthree\r\n";
    let open = "alpha\nbeta";
    repo.write("dos.txt", dos);
    repo.write("open.txt", open);
    repo.commit_all("endings");
    repo.write("dos.txt", "one\r\nzwei\r\nthree\r\nvier\r\n");
    repo.write("open.txt", "alpha\nbeta\ngamma");

    let first = revert_hunk(&repo.root, &diff_of(&repo, "dos.txt"), 0).unwrap();
    let second = revert_hunk(&repo.root, &diff_of(&repo, "open.txt"), 0).unwrap();

    assert_eq!(repo.read("dos.txt"), dos);
    assert_eq!(repo.read("open.txt"), open);

    reapply(&repo.root, &first.backup);
    reapply(&repo.root, &second.backup);
    assert_eq!(repo.read("dos.txt"), "one\r\nzwei\r\nthree\r\nvier\r\n");
    assert_eq!(repo.read("open.txt"), "alpha\nbeta\ngamma");
}

#[test]
fn a_binary_file_is_discarded_with_a_patch_that_can_bring_it_back() {
    let repo = Repo::new();
    let before = [0u8, 1, 2, 3, 4, 5, 6, 7];
    let after = [7u8, 6, 5, 4, 0, 0, 0, 9, 9];
    support::write(&repo.root, "blob.bin", &before);
    repo.commit_all("blob");
    support::write(&repo.root, "blob.bin", &after);
    let file = diff_of(&repo, "blob.bin");
    assert!(file.binary);
    assert!(matches!(
        revert_hunk(&repo.root, &file, 0),
        Err(GitError::Stale)
    ));

    let reverted = discard_file(&repo.root, &file).unwrap();

    assert_eq!(fs::read(repo.path("blob.bin")).unwrap(), before);
    reapply(&repo.root, &reverted.backup);
    assert_eq!(fs::read(repo.path("blob.bin")).unwrap(), after);
}

#[test]
fn a_renamed_file_goes_back_to_its_old_name() {
    let repo = Repo::new();
    let original = support::lines(12);
    repo.write("old name.txt", &original);
    repo.commit_all("file");
    repo.git(&["mv", "old name.txt", "new name.txt"]);
    repo.write(
        "new name.txt",
        &support::replace_line(&original, 6, "line six"),
    );
    let file = diff_of(&repo, "new name.txt");
    assert_eq!(file.kind, ChangeKind::Renamed);
    assert_eq!(file.hunks.len(), 1);

    revert_hunk(&repo.root, &file, 0).unwrap();
    assert_eq!(repo.read("new name.txt"), original);

    discard_file(&repo.root, &diff_of(&repo, "new name.txt")).unwrap();
    assert_eq!(repo.read("old name.txt"), original);
    assert!(!repo.path("new name.txt").exists());
    assert!(snapshot(&repo.root).unwrap().is_clean());
}

#[test]
fn a_linked_worktree_keeps_its_patches_in_its_own_git_folder() {
    let repo = Repo::new();
    let linked = repo.worktree("linked", "feature");
    support::write(&linked, "README.md", b"# Rewritten\n");
    let file = changes(&linked).unwrap().remove(0);

    let reverted = revert_hunk(&linked, &file, 0).unwrap();

    assert_eq!(
        fs::read_to_string(linked.join("README.md")).unwrap(),
        "# Fixture\n"
    );
    assert!(
        reverted
            .backup
            .starts_with(repo.path(".git/worktrees/linked/usta/reverted"))
    );
    assert!(backups(&repo.path(".git")).is_empty());
    assert!(snapshot(&repo.root).unwrap().is_clean());
}

#[test]
fn conflicted_files_are_left_to_the_user() {
    let repo = Repo::new();
    repo.write("shared.txt", "base\n");
    repo.commit_all("base");
    repo.git(&["switch", "--quiet", "-c", "other"]);
    repo.write("shared.txt", "theirs\n");
    repo.commit_all("theirs");
    repo.git(&["switch", "--quiet", "main"]);
    repo.write("shared.txt", "ours\n");
    repo.commit_all("ours");
    assert!(
        !support::try_git(&repo.root, &["merge", "--no-edit", "other"])
            .status
            .success()
    );
    let file = diff_of(&repo, "shared.txt");
    assert_eq!(file.kind, ChangeKind::Conflicted);
    let marked = repo.read("shared.txt");

    assert!(matches!(
        revert_hunk(&repo.root, &file, 0),
        Err(GitError::Conflicted(path)) if path == "shared.txt"
    ));
    assert!(matches!(
        discard_file(&repo.root, &file),
        Err(GitError::Conflicted(_))
    ));
    assert_eq!(repo.read("shared.txt"), marked);
    assert!(snapshot(&repo.root).unwrap().has_conflicts());
}

#[test]
fn symbolic_links_are_compared_and_reverted_as_links() {
    let repo = Repo::new();
    std::os::unix::fs::symlink("README.md", repo.path("link")).unwrap();
    repo.commit_all("link");
    fs::remove_file(repo.path("link")).unwrap();
    std::os::unix::fs::symlink("elsewhere.md", repo.path("link")).unwrap();
    std::os::unix::fs::symlink("README.md", repo.path("fresh-link")).unwrap();
    let changed = diff_of(&repo, "link");
    let fresh = diff_of(&repo, "fresh-link");
    let texts: Vec<_> = changed.hunks[0]
        .lines
        .iter()
        .map(|line| (line.text.as_str(), line.missing_newline))
        .collect();
    assert_eq!(texts, [("README.md", true), ("elsewhere.md", true)]);
    assert_eq!(
        (changed.kind, fresh.kind),
        (ChangeKind::Modified, ChangeKind::Untracked)
    );

    revert_hunk(&repo.root, &changed, 0).unwrap();
    let reverted = discard_file(&repo.root, &fresh).unwrap();

    assert_eq!(
        fs::read_link(repo.path("link")).unwrap(),
        Path::new("README.md")
    );
    assert!(fs::symlink_metadata(repo.path("fresh-link")).is_err());
    assert!(snapshot(&repo.root).unwrap().is_clean());
    reapply(&repo.root, &reverted.backup);
    assert_eq!(
        fs::read_link(repo.path("fresh-link")).unwrap(),
        Path::new("README.md")
    );
    assert_eq!(repo.read("README.md"), "# Fixture\n");
}
