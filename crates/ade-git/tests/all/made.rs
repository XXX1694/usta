use ade_git::{CommitId, Made, Since, commits_made, commits_named, commits_since};

use crate::support::Repo;

fn told(commits: &[Made]) -> Vec<(&str, u32, u32, u32)> {
    let told = commits.iter();
    let told = told.map(|made| (made.subject.as_str(), made.files, made.added, made.removed));
    told.collect()
}

fn on_a_branch() -> Repo {
    let repo = Repo::new();
    repo.write("notes.txt", "one\ntwo\n");
    repo.commit_all("notes");
    repo.git(&["switch", "--quiet", "-c", "feature/face-id"]);
    repo.write("notes.txt", "one\n2\nthree\n");
    repo.write("lib/a name with spaces.txt", "a\nb\n");
    repo.commit_all("Face ID on the sign-in screen");
    repo.write("picture.bin", "\0\u{1}\0");
    repo.commit_all("A picture");
    repo
}

#[test]
fn the_commits_of_a_branch_are_told_with_what_they_change() {
    let repo = on_a_branch();
    let made = commits_made(&repo.root, Since::Base("main"), 6).unwrap();
    assert_eq!(
        told(&made),
        [
            ("A picture", 1, 0, 0),
            ("Face ID on the sign-in screen", 2, 4, 1),
        ]
    );
    assert_eq!(made[0].id.to_string(), repo.git(&["rev-parse", "HEAD"]));
    let newest = commits_made(&repo.root, Since::Base("main"), 1).unwrap();
    assert_eq!(told(&newest), [("A picture", 1, 0, 0)]);
    let last = commits_made(&repo.root, Since::Ever, 1).unwrap();
    assert_eq!(last, newest);
    let ever = commits_made(&repo.root, Since::Ever, 6).unwrap();
    assert_eq!(ever.len(), 4, "from the very first one");
}

#[test]
fn a_commit_names_its_files_and_its_time() {
    let repo = on_a_branch();
    repo.write("меню.txt", "латте\nраф\nкакао\n");
    repo.commit_all("The menu");
    repo.git(&["mv", "меню.txt", "the menu.txt"]);
    repo.write("notes.txt", "one\n");
    repo.commit_all("The menu is called otherwise");
    let made = commits_made(&repo.root, Since::Ever, 6).unwrap();
    let paths = |at: usize| -> Vec<&str> { made[at].paths.iter().map(String::as_str).collect() };
    let mut moved = paths(0);
    moved.sort_unstable();
    assert_eq!(moved, ["notes.txt", "the menu.txt", "меню.txt"]);
    assert_eq!((made[0].files, made[0].added, made[0].removed), (2, 0, 2));
    assert_eq!(paths(1), ["меню.txt"]);
    assert_eq!(paths(3), ["lib/a name with spaces.txt", "notes.txt"]);
    let second = repo.git(&["show", "-s", "--format=%ct", "HEAD"]);
    assert_eq!(made[0].at.to_string(), second.trim());
}

#[test]
fn what_is_on_the_server_is_not_told_again() {
    let repo = on_a_branch();
    let there = "refs/remotes/origin/feature/face-id";
    repo.git(&["remote", "add", "origin", "/nowhere"]);
    repo.git(&["update-ref", there, "HEAD~1"]);
    repo.git(&[
        "branch",
        "--quiet",
        "--set-upstream-to=origin/feature/face-id",
    ]);
    let left = commits_made(&repo.root, Since::TheServer, 6).unwrap();
    assert_eq!(told(&left), [("A picture", 1, 0, 0)]);
    repo.git(&["update-ref", there, "HEAD"]);
    let left = commits_made(&repo.root, Since::TheServer, 6).unwrap();
    assert!(left.is_empty());
}

#[test]
fn a_commit_is_found_by_its_name_with_its_hour() {
    let repo = on_a_branch();
    let head = repo.git(&["rev-parse", "HEAD"]);
    let gone = "0123456789012345678901234567890123456789".to_owned();
    let asked = [&gone, &head].map(|hash| CommitId::parse(hash).unwrap());
    let named = commits_named(&repo.root, &asked).unwrap();
    let [only] = named.as_slice() else {
        panic!("{named:?}");
    };
    assert_eq!((&only.hash, only.subject.as_str()), (&head, "A picture"));
    let second = repo.git(&["show", "-s", "--format=%ct", "HEAD"]);
    assert_eq!(only.at.timestamp().to_string(), second);
    assert_eq!(commits_named(&repo.root, &[]).unwrap(), []);
}

#[test]
fn what_each_commit_took_along_is_told_from_the_first_one() {
    let repo = on_a_branch();
    let told = commits_since(&repo.root, "main").unwrap();
    let paths: Vec<Vec<&str>> = told
        .iter()
        .map(|landed| landed.paths.iter().map(String::as_str).collect())
        .collect();
    assert_eq!(
        paths,
        [
            vec!["lib/a name with spaces.txt", "notes.txt"],
            vec!["picture.bin"],
        ]
    );
    assert!(told[0].at > 0 && told[0].at <= told[1].at);
    assert!(commits_since(&repo.root, "HEAD").unwrap().is_empty());
}
