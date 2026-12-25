use std::fs;

use crate::support;
use crate::support::Repo;
use ade_git::{FileDiff, GitError, changes, discard_every, discard_file, restore, revert_hunk};

fn diff_of(repo: &Repo, path: &str) -> FileDiff {
    changes(&repo.root)
        .unwrap()
        .into_iter()
        .find(|file| file.path == path)
        .unwrap()
}

fn story(repo: &Repo) -> (String, String) {
    let original = support::lines(30);
    repo.write("story.txt", &original);
    repo.commit_all("story");
    let edited = support::replace_line(&original, 4, "line four");
    let edited = support::replace_line(&edited, 22, "line twenty-two");
    repo.write("story.txt", &edited);
    (original, edited)
}

fn status(repo: &Repo) -> String {
    repo.git(&["status", "--porcelain"])
}

#[test]
fn a_reverted_hunk_comes_back_staged_as_it_was() {
    let repo = Repo::new();
    let (_, edited) = story(&repo);
    repo.git(&["add", "story.txt"]);
    let before = status(&repo);
    let reverted = revert_hunk(&repo.root, &diff_of(&repo, "story.txt"), 0).unwrap();

    restore(&repo.root, &reverted).unwrap();

    assert_eq!(repo.read("story.txt"), edited);
    assert_eq!(status(&repo), before);
}

#[test]
fn a_discarded_edit_and_a_discarded_new_file_come_back() {
    let repo = Repo::new();
    let (_, edited) = story(&repo);
    repo.write("new.txt", "fresh\n");
    repo.write("staged.txt", "kept\n");
    repo.git(&["add", "staged.txt"]);
    let before = status(&repo);

    let taken: Vec<_> = ["story.txt", "new.txt", "staged.txt"]
        .into_iter()
        .map(|path| discard_file(&repo.root, &diff_of(&repo, path)).unwrap())
        .collect();
    for reverted in &taken {
        restore(&repo.root, reverted).unwrap();
    }

    assert_eq!(repo.read("story.txt"), edited);
    assert_eq!(repo.read("new.txt"), "fresh\n");
    assert_eq!(repo.read("staged.txt"), "kept\n");
    assert_eq!(status(&repo), before);
}

#[test]
fn everything_discarded_at_once_comes_back_at_once() {
    let repo = Repo::new();
    let (_, edited) = story(&repo);
    repo.write("new.txt", "fresh\n");
    repo.write("staged.txt", "kept\n");
    repo.git(&["add", "staged.txt"]);
    let before = status(&repo);

    let files = changes(&repo.root).unwrap();
    let taken = discard_every(&repo.root, &files).unwrap();
    assert!(changes(&repo.root).unwrap().is_empty());
    restore(&repo.root, &taken).unwrap();

    assert_eq!(repo.read("story.txt"), edited);
    assert_eq!(repo.read("new.txt"), "fresh\n");
    assert_eq!(repo.read("staged.txt"), "kept\n");
    assert_eq!(status(&repo), before);
}

#[test]
fn a_file_that_changed_meanwhile_stops_the_whole_discard() {
    let repo = Repo::new();
    let (_, edited) = story(&repo);
    repo.write("zebra.txt", "fresh\n");
    let files = changes(&repo.root).unwrap();
    repo.write("zebra.txt", "written since\n");

    let taken = discard_every(&repo.root, &files);

    let stopped = taken.unwrap_err();
    assert!(matches!(stopped.error, GitError::Stale));
    assert!(stopped.left.is_none(), "nothing was touched");
    assert_eq!(repo.read("story.txt"), edited);
    assert_eq!(repo.read("zebra.txt"), "written since\n");
}

fn patches(repo: &Repo) -> usize {
    let shelf = repo.root.join(".git/usta/reverted");
    fs::read_dir(shelf).map_or(0, Iterator::count)
}

#[test]
fn a_discard_of_many_files_leaves_one_patch() {
    let repo = Repo::new();
    story(&repo);
    for at in 0..5 {
        repo.write(&format!("new_{at}.txt"), "fresh\n");
    }
    let files = changes(&repo.root).unwrap();
    discard_every(&repo.root, &files).unwrap();
    assert_eq!(patches(&repo), 1, "older ones are not pushed out");
}

#[test]
fn without_a_place_for_the_patch_nothing_is_discarded() {
    let repo = Repo::new();
    let (_, edited) = story(&repo);
    repo.write("new.txt", "fresh\n");
    repo.write(".git/usta", "a file where the folder should be");
    let files = changes(&repo.root).unwrap();
    let stopped = discard_every(&repo.root, &files).unwrap_err();
    assert!(stopped.left.is_none());
    assert_eq!(repo.read("story.txt"), edited);
    assert_eq!(repo.read("new.txt"), "fresh\n");
}

#[test]
fn what_cannot_be_put_back_is_named_and_can_be_brought_back_later() {
    let repo = Repo::new();
    repo.write(".gitattributes", "middle.txt filter=agent\n");
    repo.write("middle.txt", "one\n");
    repo.write("zebra.txt", "one\n");
    repo.commit_all("two files");
    let writes = "[ -e .git/wrote ] || { echo agent > again.txt; echo more >> zebra.txt; touch .git/wrote; }; cat";
    repo.git(&["config", "filter.agent.smudge", writes]);
    repo.write("again.txt", "words of the person\n");
    repo.write("middle.txt", "one and a half\n");
    repo.write("zebra.txt", "two\n");
    let mut files = changes(&repo.root).unwrap();
    files.sort_by(|one, other| one.path.cmp(&other.path));
    let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(paths, ["again.txt", "middle.txt", "zebra.txt"]);

    let stopped = discard_every(&repo.root, &files).unwrap_err();

    assert!(matches!(stopped.error, GitError::Stale));
    assert_eq!(repo.read("zebra.txt"), "two\nmore\n");
    assert_eq!(repo.read("middle.txt"), "one and a half\n", "it came back");
    assert_eq!(repo.read("again.txt"), "agent\n");
    let left = stopped.left.expect("the words of the person are not lost");
    assert_eq!(left.files, 1);
    let kept = fs::read_to_string(&left.reverted.backup).unwrap();
    assert!(kept.contains("words of the person"), "{kept}");

    fs::remove_file(repo.root.join("again.txt")).unwrap();
    restore(&repo.root, &left.reverted).unwrap();
    assert_eq!(repo.read("again.txt"), "words of the person\n");
}

#[test]
fn an_undo_that_no_longer_fits_changes_nothing() {
    let repo = Repo::new();
    story(&repo);
    repo.write("new.txt", "fresh\n");
    let hunk = revert_hunk(&repo.root, &diff_of(&repo, "story.txt"), 0).unwrap();
    let file = discard_file(&repo.root, &diff_of(&repo, "new.txt")).unwrap();
    let moved_on = support::replace_line(&repo.read("story.txt"), 4, "written since");
    repo.write("story.txt", &moved_on);
    repo.write("new.txt", "written since\n");

    assert!(matches!(restore(&repo.root, &hunk), Err(GitError::Stale)));
    assert!(matches!(restore(&repo.root, &file), Err(GitError::Stale)));

    assert_eq!(repo.read("story.txt"), moved_on);
    assert_eq!(repo.read("new.txt"), "written since\n");

    fs::remove_file(&hunk.backup).unwrap();
    assert!(restore(&repo.root, &hunk).is_err());
}
