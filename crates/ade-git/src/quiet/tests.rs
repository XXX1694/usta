use super::*;
use crate::run::isolate;

const THEIRS: &str = "1111111111111111111111111111111111111111";
const HIS: &str = "2222222222222222222222222222222222222222";

fn no_tree() -> Result<Staged, GitError> {
    Ok(Staged {
        tree: None,
        is_whole: true,
    })
}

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
    assert!(quiet.lasts(&git, || Ok(true), no_tree));
    git.run(&["commit", "--quiet", "--allow-empty", "-m", "his"])
        .unwrap();
    fs::write(place("index.lock"), "").unwrap();
    assert!(
        quiet.lasts(&git, || Ok(true), no_tree),
        "half a checkout is worse"
    );
    fs::remove_file(place("index.lock")).unwrap();
    assert!(!quiet.lasts(&git, || Ok(true), no_tree));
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
        !quiet.lasts(&git, || Ok(true), no_tree),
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
    assert!(quiet.lasts(&git, || Ok(true), no_tree));
    fs::remove_file(&merge_head).unwrap();
    assert!(
        !quiet.lasts(&git, || Ok(true), no_tree),
        "somebody took it back"
    );

    git.run(&["branch", "side"]).unwrap();
    git.run(&["checkout", "--quiet", "side"]).unwrap();
    git.run(&["commit", "--quiet", "--allow-empty", "-m", "side"])
        .unwrap();
    git.run(&["checkout", "--quiet", "-"]).unwrap();
    let side = git.text(&["rev-parse", "side"]).unwrap();
    let mut quiet = Quiet::around(folder.path(), &side, "side", None).unwrap();
    git.run(&["merge", "--quiet", "--no-ff", "--no-edit", "side"])
        .unwrap();
    assert!(quiet.lasts(&git, || Ok(true), no_tree), "it has arrived");

    let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main", None).unwrap();
    git.run(&["commit", "--quiet", "--allow-empty", "-m", "his"])
        .unwrap();
    assert!(!quiet.lasts(&git, || Ok(true), no_tree));
}

#[test]
fn a_merge_that_left_the_index_again_was_taken_back() {
    let folder = folder();
    let git = Git::at(folder.path());
    let index = folder.path().join(".git/index");
    let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main", None).unwrap();
    assert!(
        quiet.lasts(&git, || Ok(false), no_tree),
        "it has not come yet"
    );
    fs::write(&index, "merged").unwrap();
    assert!(quiet.lasts(&git, || Ok(true), no_tree));
    fs::write(&index, "merged, and a check staged a file").unwrap();
    assert!(quiet.lasts(&git, || Ok(true), no_tree));
    fs::write(&index, "as before").unwrap();
    assert!(!quiet.lasts(&git, || Ok(false), no_tree));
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
        !quiet.lasts(&git, || Ok(false), no_tree),
        "it came and went between two looks"
    );
    fs::remove_file(place("AUTO_MERGE")).unwrap();

    let mut quiet = around();
    fs::write(place("index"), "merged, and taken back").unwrap();
    assert!(quiet.lasts(&git, || Ok(false), no_tree));
    fs::write(place("AUTO_MERGE"), format!("{HIS}\n")).unwrap();
    assert!(
        !quiet.lasts(&git, || Ok(false), no_tree),
        "the sign came after the look"
    );

    let mut quiet = around();
    fs::write(place("index"), "refreshed").unwrap();
    assert!(
        quiet.lasts(&git, || Ok(false), no_tree),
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
    assert!(quiet.lasts(&git, || Ok(true), no_tree));
    assert!(!quiet.is_done, "a reset of the check itself");
    says(HIS, &head);
    assert!(quiet.lasts(&git, || Ok(true), no_tree));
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
        quiet.lasts(&mute, || Ok(true), no_tree),
        "a merge that is made goes on"
    );
    assert!(!quiet.is_done, "and is asked about again");
    assert!(quiet.lasts(&git, || Ok(true), no_tree));
    assert!(quiet.is_done);

    let mut quiet = Quiet::around(folder.path(), THEIRS, "origin/main", None).unwrap();
    quiet.was_there = true;
    fs::write(folder.path().join(".git/index"), "changed").unwrap();
    let fails = || Err(GitError::Disturbed);
    assert!(
        quiet.lasts(&git, fails, no_tree),
        "not knowing is no answer"
    );
    assert!(!quiet.lasts(&git, || Ok(false), no_tree), "it looks again");
}

struct Check {
    folder: tempfile::TempDir,
    quiet: Quiet,
}

const MERGED: &str = "3333333333333333333333333333333333333333";
const OF_HEAD: &str = "4444444444444444444444444444444444444444";
const MIXED: &str = "5555555555555555555555555555555555555555";
const A_PART: &str = "6666666666666666666666666666666666666666";

impl Check {
    fn runs() -> Self {
        let folder = folder();
        let gate = folder.path().join("gate");
        fs::create_dir(&gate).unwrap();
        let around = Quiet::around(folder.path(), THEIRS, "origin/main", Some(MERGED));
        let mut quiet = around.unwrap();
        quiet.is_told_by(gate.join("came"));
        for told in ["came", RUNS] {
            fs::write(gate.join(told), "").unwrap();
        }
        Self { folder, quiet }
    }

    fn has_stashed() -> Self {
        let mut check = Self::runs();
        let stash = check.folder.path().join(".git/refs/stash");
        fs::write(stash, format!("{HIS}\n")).unwrap();
        check.resets();
        assert!(check.lasts(OF_HEAD), "the check hides the merge");
        check
    }

    fn writes(&self, tree: &str, is_the_check: bool) {
        let index = self.folder.path().join(".git/index");
        let new = index.with_extension("new");
        fs::write(&new, tree).unwrap();
        fs::rename(&new, &index).unwrap();
        if is_the_check {
            let told = format!("{} .git/index\n", fs::metadata(&index).unwrap().ino());
            fs::write(self.folder.path().join("gate").join(OWN), told).unwrap();
        }
    }

    fn resets(&self) {
        self.writes(OF_HEAD, true);
        self.says("merge origin/main: updating HEAD");
    }

    fn a_person_resets(&self) {
        self.says("reset: moving to HEAD");
    }

    fn says(&self, words: &str) {
        let log = self.folder.path().join(".git/logs/HEAD");
        let mut told = fs::read_to_string(&log).unwrap();
        let who = "U <u@example.invalid> 0 +0000";
        told.push_str(&format!("{HIS} {HIS} {who}\t{words}\n"));
        fs::write(log, told).unwrap();
    }

    fn lasts(&mut self, tree: &str) -> bool {
        let git = Git::at(self.folder.path());
        let stands = || Ok(tree != OF_HEAD);
        self.quiet.lasts(&git, stands, || {
            Ok(Staged {
                tree: Some(tree.to_owned()),
                is_whole: [MERGED, MIXED].contains(&tree),
            })
        })
    }
}

#[test]
fn a_person_who_resets_is_heard_also_when_the_check_gives_the_merge_back() {
    let mut check = Check::has_stashed();
    check.a_person_resets();
    check.writes(MERGED, true);
    assert!(!check.lasts(MERGED), "his word is the last one");
}

#[test]
fn what_the_check_writes_itself_is_no_disturbance_and_all_else_is() {
    let mut check = Check::has_stashed();
    check.writes(MERGED, true);
    assert!(check.lasts(MERGED), "given back for the tests");
    check.writes(MERGED, false);
    assert!(
        check.lasts(MERGED),
        "a look of an editor refreshes the index"
    );
    check.writes(MIXED, true);
    assert!(check.lasts(MIXED), "the check formats a file");
    check.writes(MIXED, false);
    assert!(check.lasts(MIXED));
    check.writes(OF_HEAD, false);
    assert!(!check.lasts(OF_HEAD), "somebody put the files back");
    for tree in [MIXED, OF_HEAD] {
        let mut check = Check::has_stashed();
        check.writes(MERGED, true);
        assert!(check.lasts(MERGED));
        check.writes(tree, false);
        assert!(!check.lasts(tree), "some of the files are enough: {tree}");
    }
}

#[test]
fn files_put_back_before_anybody_saw_them_given_back_are_no_refresh() {
    let mut check = Check::has_stashed();
    check.writes(OF_HEAD, false);
    assert!(check.lasts(OF_HEAD), "an editor looked while it was hidden");
    check.writes(MERGED, true);
    check.writes(OF_HEAD, false);
    assert!(
        !check.lasts(OF_HEAD),
        "the check had given it back meanwhile"
    );
}

#[test]
fn a_reset_by_a_check_that_has_not_stashed_is_heard_at_the_first_look() {
    let mut check = Check::runs();
    check.writes(MERGED, false);
    assert!(check.lasts(MERGED));
    check.writes(OF_HEAD, true);
    assert!(!check.lasts(OF_HEAD), "nobody waits for it to come back");
}

#[test]
fn the_mark_of_the_check_does_not_cover_somebody_who_puts_files_back() {
    for tree in [OF_HEAD, A_PART] {
        let mut check = Check::has_stashed();
        check.writes(MERGED, true);
        assert!(check.lasts(MERGED), "given back for the tests");
        check.writes(tree, false);
        check.writes(tree, true);
        assert!(!check.lasts(tree), "the check wrote after him: {tree}");
    }
}

#[test]
fn a_part_of_the_merge_is_enough_while_the_check_gives_it_back() {
    let mut check = Check::has_stashed();
    check.writes(A_PART, true);
    assert!(check.lasts(A_PART), "it is on its way");
    check.writes(MERGED, true);
    assert!(check.lasts(MERGED));
}

#[test]
fn the_word_of_a_reset_counts_until_the_merge_stands_again() {
    let mut check = Check::has_stashed();
    check.writes(MERGED, true);
    assert!(check.lasts(MERGED));
    check.resets();
    assert!(check.lasts(OF_HEAD), "the check hides it once more");
    check.writes(MERGED, true);
    assert!(check.lasts(MERGED));
    check.writes(OF_HEAD, true);
    assert!(!check.lasts(OF_HEAD), "nobody has said a word about this");
}

#[test]
fn a_word_read_after_the_merge_stands_again_is_spent() {
    let mut check = Check::has_stashed();
    check.writes(MERGED, true);
    assert!(check.lasts(MERGED));
    check.resets();
    check.writes(MERGED, true);
    assert!(
        check.lasts(MERGED),
        "hidden and given back between two looks"
    );
    check.writes(OF_HEAD, true);
    assert!(!check.lasts(OF_HEAD));
}
