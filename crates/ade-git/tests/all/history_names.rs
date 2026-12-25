use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::support::log::{assert_same, read};
use crate::support::{self, Repo, git};
use ade_git::{
    ChangeKind, Checkpoints, Distance, GitError, History, NameKind, Part, Standing, begin_branch,
    commit_detail, commit_page, create_branch, find_commit, watch_history,
};

fn standing_of(history: &History, subject: &str) -> Standing {
    let at = history
        .commits()
        .iter()
        .position(|commit| commit.subject.as_ref() == subject)
        .unwrap();
    history.standing(at)
}

#[test]
fn what_was_not_pushed_and_what_the_server_has_are_told_apart() {
    let repo = Repo::with_origin();
    let other = repo.base.join("other");
    let origin = repo.base.join("origin.git");
    let (from, to) = (origin.to_str().unwrap(), other.to_str().unwrap());
    git(&repo.base, &["clone", "--quiet", from, to]);
    support::write(&other, "theirs.txt", b"x\n");
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "--quiet", "-m", "theirs"]);
    git(&other, &["push", "--quiet", "origin", "main"]);
    repo.write("mine.txt", "x\n");
    repo.commit_all("mine");
    repo.write("mine.txt", "y\n");
    repo.commit_all("mine again");
    repo.git(&["fetch", "--quiet"]);

    let ours = assert_same(&repo.root);
    assert_eq!(standing_of(&ours, "initial"), Standing::Shared);
    assert_eq!(standing_of(&ours, "mine"), Standing::OnlyHere);
    assert_eq!(standing_of(&ours, "theirs"), Standing::OnlyThere);
    let expected = Distance {
        ahead: 2,
        behind: 1,
    };
    assert_eq!(ours.distance(), Some(expected));
    let tip = |subject: &str| {
        let mut commits = ours.commits().iter();
        commits.position(|commit| commit.subject.as_ref() == subject)
    };
    let theirs = ours.lines(tip("theirs").unwrap());
    assert!(
        theirs
            .iter()
            .filter(|line| line.part == Part::Below)
            .all(|line| line.far)
    );
}

#[test]
fn without_a_server_nothing_waits_to_be_pushed() {
    let repo = Repo::new();
    let ours = read(&repo.root);
    assert_eq!(ours.standing(0), Standing::Shared);
    assert_eq!(ours.distance(), None);
}

#[test]
fn commits_of_the_server_ahead_of_me_continue_my_line() {
    let repo = Repo::with_origin();
    repo.write("a.txt", "a\n");
    repo.commit_all("on the server");
    repo.git(&["push", "--quiet", "origin", "main"]);
    repo.git(&["reset", "--quiet", "--hard", "HEAD~1"]);
    let ours = assert_same(&repo.root);
    assert_eq!(ours.standing(0), Standing::OnlyThere);
    assert_eq!((ours.lane(0), ours.lane(1)), (0, 0));
}

#[test]
fn a_worktree_is_a_living_branch() {
    let repo = Repo::new();
    let folder = repo.worktree("slot-1", "usta/login");
    support::write(&folder, "login.txt", b"x\n");
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "--quiet", "-m", "in the worktree"]);
    let bare = repo.base.join("slot-2");
    repo.git(&[
        "worktree",
        "add",
        "--quiet",
        "--detach",
        bare.to_str().unwrap(),
    ]);

    let ours = assert_same(&repo.root);
    let tip = &ours.names(0)[0];
    assert_eq!(
        (tip.kind, tip.text.as_str()),
        (NameKind::Branch, "usta/login")
    );
    assert_eq!(tip.folder.as_deref(), Some(folder.as_path()));
    assert!(!tip.here);
    let here: Vec<(NameKind, &str, bool)> = ours
        .names(1)
        .iter()
        .map(|name| (name.kind, name.text.as_str(), name.here))
        .collect();
    assert_eq!(
        here,
        [
            (NameKind::Branch, "main", true),
            (NameKind::Detached, "slot-2", false)
        ]
    );
    let from_there = read(&folder);
    assert_eq!(from_there.branch(), Some("usta/login"));
    assert_eq!(from_there.lane(0), 0, "there its own line is the first");
}

#[test]
fn the_points_an_agent_can_go_back_to_are_not_history() {
    let repo = Repo::new();
    repo.write("draft.txt", "not committed\n");
    let points = Checkpoints::of(&repo.root, "session-1").unwrap();
    points.take("before a try").unwrap();
    assert_eq!(points.list().unwrap().len(), 1);
    let ours = assert_same(&repo.root);
    assert_eq!(ours.len(), 1);
    assert_eq!(ours.names(0).len(), 1);
}

#[test]
fn a_tag_that_points_through_another_tag_is_found() {
    let repo = Repo::new();
    repo.git(&["tag", "-a", "v1", "-m", "one"]);
    repo.git(&["tag", "-a", "v1-again", "v1", "-m", "two"]);
    let tree = repo.git(&["rev-parse", "HEAD^{tree}"]);
    repo.git(&["tag", "of-a-tree", &tree]);
    let ours = assert_same(&repo.root);
    let tags: Vec<&str> = ours
        .names(0)
        .iter()
        .filter(|name| name.kind == NameKind::Tag)
        .map(|name| name.text.as_str())
        .collect();
    assert_eq!(tags, ["v1", "v1-again"]);
}

#[test]
fn a_commit_tells_its_words_and_files() {
    let repo = Repo::new();
    repo.write("old.txt", &support::lines(40));
    repo.write("gone.txt", "bye\n");
    repo.commit_all("before");
    repo.git(&["mv", "old.txt", "new.txt"]);
    repo.git(&["rm", "--quiet", "gone.txt"]);
    repo.write("README.md", "# Fixture\n\nMore.\n");
    repo.write("deep/er/added.txt", "a\nb\n");
    repo.commit_all("Move things\n\nBecause they were\nin the way.");
    let id = find_commit(&repo.root, "HEAD").unwrap();
    let told = commit_detail(&repo.root, id).unwrap();
    assert_eq!(told.subject, "Move things");
    assert_eq!(told.body, "Because they were\nin the way.");
    assert_eq!((told.author.as_str(), told.left_out), ("Usta", 0));
    let files: Vec<(&str, ChangeKind, u32, u32)> = told
        .files
        .iter()
        .map(|file| (file.path.as_str(), file.kind, file.added, file.removed))
        .collect();
    assert_eq!(
        files,
        [
            ("README.md", ChangeKind::Modified, 2, 0),
            ("deep/er/added.txt", ChangeKind::Added, 2, 0),
            ("gone.txt", ChangeKind::Deleted, 0, 1),
            ("new.txt", ChangeKind::Renamed, 0, 0),
        ]
    );
    assert_eq!(told.files[3].old_path.as_deref(), Some("old.txt"));
}

#[test]
fn the_first_commit_shows_all_its_files_and_a_merge_what_it_brought() {
    let repo = Repo::new();
    let first = find_commit(&repo.root, "HEAD").unwrap();
    assert_eq!(commit_detail(&repo.root, first).unwrap().files.len(), 1);
    repo.git(&["checkout", "--quiet", "-b", "side"]);
    repo.write("side.txt", "side\n");
    repo.commit_all("side");
    repo.git(&["checkout", "--quiet", "main"]);
    repo.write("main.txt", "main\n");
    repo.commit_all("main");
    repo.git(&["merge", "--quiet", "--no-ff", "-m", "merge", "side"]);
    let merge = find_commit(&repo.root, "HEAD").unwrap();
    let files = commit_detail(&repo.root, merge).unwrap().files;
    let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(paths, ["side.txt"]);
}

#[test]
fn a_branch_from_a_commit_leaves_the_folder_alone() {
    let repo = Repo::new();
    let first = find_commit(&repo.root, "HEAD").unwrap();
    repo.write("a.txt", "a\n");
    repo.commit_all("second");
    repo.write("a.txt", "not committed\n");
    create_branch(&repo.root, " from-here ", first).unwrap();
    assert_eq!(repo.git(&["rev-parse", "from-here"]), first.to_string());
    assert_eq!(repo.git(&["branch", "--show-current"]), "main");
    assert_eq!(repo.read("a.txt"), "not committed\n");
    assert!(matches!(
        create_branch(&repo.root, "from-here", first),
        Err(GitError::BranchExists(_))
    ));
    for name in ["", "-d", "two words", "a..b", "@{-1}"] {
        assert!(
            matches!(
                create_branch(&repo.root, name, first),
                Err(GitError::InvalidName(_))
            ),
            "{name}"
        );
    }
}

#[test]
fn only_a_server_on_github_has_a_page_for_a_commit() {
    let repo = Repo::with_origin();
    let id = find_commit(&repo.root, "HEAD").unwrap();
    assert_eq!(commit_page(&repo.root, id), None);
    let address = "git@github.com:someone/some-project.git";
    repo.git(&["remote", "set-url", "origin", address]);
    let page = format!("https://github.com/someone/some-project/commit/{id}");
    assert_eq!(commit_page(&repo.root, id), Some(page));
}

fn wait_for(calls: &AtomicUsize, earlier: usize) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while calls.load(Ordering::SeqCst) <= earlier {
        assert!(Instant::now() < deadline, "the watcher stayed silent");
        thread::sleep(Duration::from_millis(40));
    }
}

#[test]
fn a_commit_in_any_worktree_is_heard() {
    let repo = Repo::new();
    let folder = repo.worktree("slot-1", "usta/login");
    let calls = Arc::new(AtomicUsize::new(0));
    let heard = Arc::clone(&calls);
    let _watch = watch_history(&repo.root, move || {
        heard.fetch_add(1, Ordering::SeqCst);
    })
    .unwrap();
    thread::sleep(Duration::from_millis(1_500));
    for place in [&folder, &repo.root] {
        let before = calls.load(Ordering::SeqCst);
        support::write(place, "new.txt", b"x\n");
        git(place, &["add", "-A"]);
        git(place, &["commit", "--quiet", "-m", "new"]);
        wait_for(&calls, before);
        thread::sleep(Duration::from_millis(1_200));
    }
    let before = calls.load(Ordering::SeqCst);
    repo.write("not-committed.txt", "x\n");
    thread::sleep(Duration::from_millis(1_200));
    assert_eq!(
        calls.load(Ordering::SeqCst),
        before,
        "files are not history"
    );
}

#[test]
fn a_branch_begins_where_nobody_stands_on_one() {
    let repo = Repo::new();
    repo.write("a.txt", "one\n");
    repo.commit_all("first");
    repo.git(&["checkout", "--quiet", "--detach"]);
    repo.write("a.txt", "two\n");

    begin_branch(&repo.root, " coupons ").unwrap();

    let branch = repo.git(&["branch", "--show-current"]);
    assert_eq!(branch.trim(), "coupons");
    assert_eq!(repo.read("a.txt"), "two\n", "the edits come along");
    let again = begin_branch(&repo.root, "coupons");
    assert!(matches!(again, Err(GitError::BranchExists(_))));
}
