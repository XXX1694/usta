use super::*;
use crate::run::isolate;

const THEIRS: &str = "1111111111111111111111111111111111111111";
const HIS: &str = "2222222222222222222222222222222222222222";

fn folder() -> tempfile::TempDir {
    isolate();
    let folder = tempfile::tempdir().unwrap();
    let git = Git::at(folder.path());
    git.run(&["init", "--quiet"]).unwrap();
    git.run(&["commit", "--quiet", "--allow-empty", "-m", "one"])
        .unwrap();
    folder
}

#[test]
fn a_moved_head_waits_until_the_files_are_written() {
    let folder = folder();
    let git = Git::at(folder.path());
    let place = |name: &str| folder.path().join(".git").join(name);
    let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main", None).unwrap();
    assert!(quiet.lasts(&git, || Ok(true)));
    git.run(&["commit", "--quiet", "--allow-empty", "-m", "his"])
        .unwrap();
    fs::write(place("index.lock"), "").unwrap();
    assert!(quiet.lasts(&git, || Ok(true)), "half a checkout is worse");
    fs::remove_file(place("index.lock")).unwrap();
    assert!(!quiet.lasts(&git, || Ok(true)));
}

#[test]
fn a_merge_of_somebody_else_is_seen_also_while_he_writes() {
    let folder = folder();
    let git = Git::at(folder.path());
    let place = |name: &str| folder.path().join(".git").join(name);
    let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main", None).unwrap();
    fs::write(place("index.lock"), "").unwrap();
    fs::write(place("MERGE_HEAD"), HIS).unwrap();
    assert!(
        !quiet.lasts(&git, || Ok(true)),
        "he could not begin while we write"
    );
    assert!(!quiet.writes(), "the lock is his");
    fs::remove_file(place("MERGE_HEAD")).unwrap();
    assert!(quiet.writes());
}

#[test]
fn our_own_steps_are_no_disturbance_and_those_of_others_are() {
    let folder = folder();
    let git = Git::at(folder.path());
    let merge_head = folder.path().join(".git/MERGE_HEAD");
    let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main", None).unwrap();
    fs::write(&merge_head, format!("{THEIRS}\n")).unwrap();
    assert!(quiet.lasts(&git, || Ok(true)));
    fs::remove_file(&merge_head).unwrap();
    assert!(!quiet.lasts(&git, || Ok(true)), "somebody took it back");

    git.run(&["branch", "side"]).unwrap();
    git.run(&["checkout", "--quiet", "side"]).unwrap();
    git.run(&["commit", "--quiet", "--allow-empty", "-m", "side"])
        .unwrap();
    git.run(&["checkout", "--quiet", "-"]).unwrap();
    let side = git.text(&["rev-parse", "side"]).unwrap();
    let mut quiet = Quiet::around(folder.path(), &side, "side", None).unwrap();
    git.run(&["merge", "--quiet", "--no-ff", "--no-edit", "side"])
        .unwrap();
    assert!(quiet.lasts(&git, || Ok(true)), "it has arrived");

    let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main", None).unwrap();
    git.run(&["commit", "--quiet", "--allow-empty", "-m", "his"])
        .unwrap();
    assert!(!quiet.lasts(&git, || Ok(true)));
}

#[test]
fn a_merge_that_left_the_index_again_was_taken_back() {
    let folder = folder();
    let git = Git::at(folder.path());
    let index = folder.path().join(".git/index");
    let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main", None).unwrap();
    assert!(quiet.lasts(&git, || Ok(false)), "it has not come yet");
    fs::write(&index, "merged").unwrap();
    assert!(quiet.lasts(&git, || Ok(true)));
    fs::write(&index, "merged, and a check staged a file").unwrap();
    assert!(quiet.lasts(&git, || Ok(true)));
    fs::write(&index, "as before").unwrap();
    assert!(!quiet.lasts(&git, || Ok(false)));
}

#[test]
fn a_merge_taken_back_before_anybody_looked_is_seen_by_its_own_sign() {
    let folder = folder();
    let git = Git::at(folder.path());
    let place = |name: &str| folder.path().join(".git").join(name);
    let around = || Quiet::around(folder.path(), THEIRS, "origin/main", Some(HIS)).unwrap();
    let mut quiet = around();
    fs::write(place("index"), "merged").unwrap();
    fs::write(place("AUTO_MERGE"), format!("{HIS}\n")).unwrap();
    assert!(
        !quiet.lasts(&git, || Ok(false)),
        "it came and went between two looks"
    );
    fs::remove_file(place("AUTO_MERGE")).unwrap();

    let mut quiet = around();
    fs::write(place("index"), "merged, and taken back").unwrap();
    assert!(quiet.lasts(&git, || Ok(false)));
    fs::write(place("AUTO_MERGE"), format!("{HIS}\n")).unwrap();
    assert!(
        !quiet.lasts(&git, || Ok(false)),
        "the sign came after the look"
    );

    let mut quiet = around();
    fs::write(place("index"), "refreshed").unwrap();
    assert!(
        quiet.lasts(&git, || Ok(false)),
        "the sign is from an older merge"
    );
}

#[test]
fn a_line_in_the_log_that_leads_nowhere_is_no_arrival() {
    let folder = folder();
    let git = Git::at(folder.path());
    let log = folder.path().join(".git/logs/HEAD");
    let head = git.text(&["rev-parse", "HEAD"]).unwrap();
    let mut quiet = Quiet::around(folder.path(), &head, "origin/main", None).unwrap();
    let says = |from: &str, to: &str| {
        let mut told = fs::read_to_string(&log).unwrap();
        told.push_str(&format!(
            "{from} {to} U <u@example.invalid> 0 +0000\tmerge origin/main: updating HEAD\n"
        ));
        fs::write(&log, told).unwrap();
    };
    says(&head, &head);
    assert!(quiet.lasts(&git, || Ok(true)));
    assert!(!quiet.is_done, "a reset of the check itself");
    says(HIS, &head);
    assert!(quiet.lasts(&git, || Ok(true)));
    assert!(quiet.is_done, "told before the branch itself has moved");
}

#[test]
fn a_git_that_cannot_be_asked_decides_nothing() {
    let folder = folder();
    let git = Git::at(folder.path());
    let nobody = folder.path().join("gone");
    let mute = Git::at(&nobody);
    let head = git.text(&["rev-parse", "HEAD"]).unwrap();
    let mut quiet = Quiet::around(folder.path(), &head, "origin/main", None).unwrap();
    let log = folder.path().join(".git/logs/HEAD");
    let mut told = fs::read_to_string(&log).unwrap();
    told.push_str(&format!(
        "{HIS} {head} U <u@example.invalid> 0 +0000\tmerge origin/main: made\n"
    ));
    fs::write(&log, told).unwrap();
    assert!(
        quiet.lasts(&mute, || Ok(true)),
        "a merge that is made goes on"
    );
    assert!(!quiet.is_done, "and is asked about again");
    assert!(quiet.lasts(&git, || Ok(true)));
    assert!(quiet.is_done);

    let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main", None).unwrap();
    quiet.was_there = true;
    fs::write(folder.path().join(".git/index"), "changed").unwrap();
    let fails = || Err(GitError::Disturbed);
    assert!(quiet.lasts(&git, fails), "not knowing is no answer");
    assert!(!quiet.lasts(&git, || Ok(false)), "it looks again");
}
