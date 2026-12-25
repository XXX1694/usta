use std::path::PathBuf;

use crate::support::log;
use crate::support::log::{Reading, Script, assert_same, assert_told_of_its_branches, look, read};
use crate::support::{self, Repo, git};
use ade_git::{Distance, End, GitError, History, NameKind, Standing, View, read_log};

const LONG_AGO: i64 = 1_600_000_000;

fn long_line(repo: &Repo, count: usize) {
    let mut script = Script::new();
    let mut tip = script.commit_at(LONG_AGO, "main", "step 0", &[]);
    for at in 1..count {
        let seconds = LONG_AGO + i64::try_from(at).unwrap() * 60;
        tip = script.commit_at(seconds, "main", &format!("step {at}"), &[tip]);
    }
    script.put_into(&repo.root);
    repo.git(&["reset", "--quiet", "--hard", "main"]);
}

fn of_today() -> View {
    View {
        since: LONG_AGO * 2,
        ..View::default()
    }
}

fn is_drawn(history: &History, subject: &str) -> bool {
    let mut commits = history.commits().iter();
    commits.any(|commit| commit.subject.as_ref() == subject)
}

#[test]
fn a_branch_without_a_commit_does_not_hide_the_history() {
    let repo = Repo::empty();
    long_line(&repo, 3);
    repo.git(&["branch", "--quiet", "old", "main~1"]);
    repo.git(&["switch", "--quiet", "--orphan", "pages"]);
    let few = look(&repo.root, of_today());
    assert_eq!(few.len(), 3, "the branch of the project is drawn");
    assert_eq!((few.branch(), few.unborn()), (None, Some("pages")));
    assert_eq!(few.folded(), 1, "old is on the line of main");
    assert_told_of_its_branches(&repo.root, &few);
}

#[test]
fn a_project_that_only_fetched_shows_the_branch_of_the_server() {
    let theirs = Repo::with_origin();
    let origin = theirs.base.join("origin.git");
    let repo = Repo::empty();
    repo.git(&["remote", "add", "origin", origin.to_str().unwrap()]);
    repo.git(&["fetch", "--quiet", "origin"]);
    let few = look(&repo.root, of_today());
    assert_eq!(few.len(), 1);
    assert_eq!(few.unborn(), Some("main"));
    assert_eq!(few.names(0)[0].text, "origin/main");
}

#[test]
fn an_old_branch_i_stand_on_is_in_the_first_part() {
    let repo = Repo::empty();
    long_line(&repo, 1_000);
    repo.git(&["checkout", "--quiet", "-b", "old", "main~990"]);
    let mut first = None;
    read_log(&repo.root, |part| first = Some(part)).unwrap();
    let part = Reading::of(first.unwrap(), of_today(), None);
    assert_eq!(part.branch(), Some("old"));
    let at = part.place_of(part.head().unwrap()).unwrap();
    assert_eq!(part.commit(at).unwrap().subject.as_ref(), "step 9");
    assert_eq!(part.end(), End::Reading);
}

#[test]
fn nothing_is_counted_across_a_gap() {
    let theirs = Repo::with_origin();
    let mut script = Script::new();
    let mut tip = script.commit("main", "step 0", &[]);
    for at in 1..=1_000 {
        tip = script.commit("main", &format!("step {at}"), &[tip]);
    }
    script.put_into(&theirs.root);
    theirs.git(&["push", "--quiet", "--force", "origin", "main"]);
    let place = theirs.base.join("copy");
    let from = theirs.base.join("origin.git");
    let to = place.to_str().unwrap();
    git(
        &theirs.base,
        &["clone", "--quiet", from.to_str().unwrap(), to],
    );
    git(&place, &["reset", "--quiet", "--hard", "HEAD~600"]);
    let mut first = None;
    let whole = read_log(&place, |part| first = Some(part)).unwrap();
    let part = Reading::of(first.unwrap(), View::default(), None);
    let mine = part.place_of(part.head().unwrap()).unwrap();
    assert_eq!(part.commit(mine).unwrap().subject.as_ref(), "step 400");
    assert_eq!(part.distance(), None, "the way between is not read yet");
    assert_eq!(part.standing(mine), Standing::Untold);
    assert_eq!(part.standing(0), Standing::OnlyThere);
    let whole = Reading::of(whole, View::default(), Some(&part));
    let behind = Distance {
        ahead: 0,
        behind: 600,
    };
    assert_eq!(whole.distance(), Some(behind));
    let mine = whole.place_of(whole.head().unwrap()).unwrap();
    assert_eq!(whole.standing(mine), Standing::Shared);
}

#[test]
fn a_shallow_copy_that_gets_deeper_grows() {
    let theirs = Repo::with_origin();
    for step in 0..5 {
        theirs.write("a.txt", &format!("{step}\n"));
        theirs.commit_all(&format!("step {step}"));
    }
    theirs.git(&["push", "--quiet", "origin", "main"]);
    let place = theirs.base.join("copy");
    let from = format!("file://{}", theirs.base.join("origin.git").display());
    git(
        &theirs.base,
        &[
            "clone",
            "--quiet",
            "--depth",
            "2",
            &from,
            place.to_str().unwrap(),
        ],
    );
    let before = read(&place);
    assert_eq!((before.len(), before.end()), (2, End::Shallow));
    git(&place, &["fetch", "--quiet", "--deepen", "1"]);
    let deeper = before.after(&place).unwrap();
    assert_eq!((deeper.len(), deeper.end()), (3, End::Shallow));
    git(&place, &["fetch", "--quiet", "--unshallow"]);
    let whole = deeper.after(&place).unwrap();
    assert_eq!((whole.len(), whole.end()), (6, End::First));
    log::assert_told(&place, &whole);
}

#[test]
fn a_commit_that_only_a_tag_holds_claims_nothing_about_the_server() {
    let repo = Repo::with_origin();
    repo.write("a.txt", "x\n");
    repo.commit_all("tagged");
    repo.git(&["tag", "v1"]);
    repo.git(&["reset", "--quiet", "--hard", "HEAD~1"]);
    let ours = read(&repo.root);
    let of = |subject: &str| {
        let mut commits = ours.commits().iter();
        commits
            .position(|commit| commit.subject.as_ref() == subject)
            .unwrap()
    };
    assert_eq!(ours.standing(of("tagged")), Standing::Untold);
    assert_eq!(ours.standing(of("initial")), Standing::Shared);
    let id = |subject: &str| ours.commit(of(subject)).unwrap().id;
    assert!(!ours.log.is_on_origin(id("tagged")));
    assert!(ours.log.is_on_origin(id("initial")));
}

#[test]
fn an_address_nobody_pushed_to_has_no_commit() {
    let repo = Repo::new();
    repo.git(&[
        "remote",
        "add",
        "origin",
        "https://github.com/dana/shop.git",
    ]);
    let ours = read(&repo.root);
    assert!(!ours.log.is_on_origin(ours.commit(0).unwrap().id));
    assert!(!ours.has_server());
}

#[test]
fn a_name_that_points_to_a_name_is_not_a_second_one() {
    let theirs = Repo::with_origin();
    let place = theirs.base.join("copy");
    let from = theirs.base.join("origin.git");
    git(
        &theirs.base,
        &[
            "clone",
            "--quiet",
            from.to_str().unwrap(),
            place.to_str().unwrap(),
        ],
    );
    git(&place, &["checkout", "--quiet", "-b", "mine"]);
    git(&place, &["branch", "--quiet", "-D", "main"]);
    git(
        &place,
        &["symbolic-ref", "refs/heads/alias", "refs/heads/mine"],
    );
    let every = read(&place);
    let names: Vec<&str> = every
        .names(0)
        .iter()
        .map(|name| name.text.as_str())
        .collect();
    assert_eq!(names, ["mine", "origin/main"]);
    let few = look(&place, of_today());
    assert_eq!(few.folded(), 1);
    git(&place, &["symbolic-ref", "HEAD", "refs/heads/alias"]);
    assert_eq!(
        read(&place).branch(),
        Some("mine"),
        "where I am is still known"
    );
}

fn object(repo: &Repo, id: &str) -> PathBuf {
    let (folder, file) = id.split_at(2);
    repo.root.join(".git/objects").join(folder).join(file)
}

#[test]
fn a_broken_old_commit_ends_the_tree_and_does_not_take_it_away() {
    let repo = Repo::empty();
    let mut ids = Vec::new();
    for step in 0..4 {
        repo.write("a.txt", &format!("{step}\n"));
        ids.push(repo.commit_all(&format!("step {step}")));
    }
    let id = repo.git(&["rev-parse", "HEAD~2"]).trim().to_owned();
    let file = object(&repo, &id);
    support::git(&repo.base, &["--version"]);
    let mut may = std::fs::metadata(&file).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut may, 0o644);
    std::fs::set_permissions(&file, may).unwrap();
    std::fs::write(&file, b"nothing git knows").unwrap();
    let ours = read(&repo.root);
    assert_eq!(ours.len(), 2);
    assert!(is_drawn(&ours, "step 3") && is_drawn(&ours, "step 2"));
    assert_eq!(ours.end(), End::Broken);
}

#[test]
fn a_repository_that_cannot_be_read_is_not_a_folder_without_git() {
    let repo = Repo::new();
    let config = repo.root.join(".git/config");
    let mut text = std::fs::read_to_string(&config).unwrap();
    text.push_str("[core\nbroken");
    std::fs::write(&config, text).unwrap();
    let read = read_log(&repo.root, |_| ());
    assert!(matches!(read, Err(GitError::Unreadable(_))));
    let bare = tempfile::tempdir().unwrap();
    let read = read_log(bare.path(), |_| ());
    assert!(matches!(read, Err(GitError::NotARepository(_))));
    let gone = read_log(&bare.path().join("shop"), |_| ());
    assert!(matches!(gone, Err(GitError::NoFolder(_))));
}

#[test]
fn a_branch_that_was_just_made_is_named_and_costs_no_line() {
    let repo = Repo::empty();
    long_line(&repo, 3);
    repo.git(&["branch", "--quiet", "try", "main~1"]);
    let few = look(&repo.root, of_today());
    assert_eq!((few.names(1).len(), few.folded()), (0, 1));
    let view = View {
        named: vec!["try".to_owned()],
        ..of_today()
    };
    let named = look(&repo.root, view);
    assert_eq!(named.names(1)[0].text, "try");
    assert_eq!((named.width(), named.folded()), (1, 0));
    assert_eq!(named.names(1)[0].kind, NameKind::Branch);
    let same = assert_same(&repo.root);
    assert_eq!(same.end(), End::First);
}
