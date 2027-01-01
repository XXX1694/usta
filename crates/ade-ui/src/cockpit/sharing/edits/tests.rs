use std::collections::HashSet;

use ade_git::Elsewhere;

use super::*;

const ROOT: &str = "/work/harbor";
const FILE: &str = "/work/harbor/src/menu.js";

fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_000_000 + seconds, 0).unwrap()
}

impl Sharing {
    fn looks(&mut self, (here, at_work): (&[SessionId], &[SessionId]), dirty: &[&str]) {
        self.looks_after(here, at_work, 0, dirty);
    }

    fn looks_after(
        &mut self,
        here: &[SessionId],
        at_work: &[SessionId],
        committed: i64,
        dirty: &[&str],
    ) {
        let elsewhere = Elsewhere {
            head_went: Some("the commit before".to_owned()),
            ..Elsewhere::default()
        };
        let gone = HashSet::new();
        let looked = Looked {
            roots: [Path::new(ROOT); 2],
            dirty,
            new: &[],
            elsewhere: &elsewhere,
            committed: Some(at(committed).timestamp()),
            at_work,
            gone_from_disk: &gone,
            a_path_appeared: false,
        };
        self.land(here, looked);
    }

    fn sees(&mut self, here: &[SessionId], committed: i64, dirty: &[&str]) {
        self.looks_after(here, &[], committed, dirty);
    }
}

#[test]
fn a_change_is_somebodys_until_it_is_committed() {
    time::hold(at(10));
    let (raf, latte) = (SessionId::new(), SessionId::new());
    let mut sharing = Sharing::default();
    assert_eq!(sharing.has_loose_edits(raf), None);
    sharing.note_an_edit(raf, FILE, at(10));
    sharing.sees(&[raf, latte], 0, &["src/menu.js"]);
    assert_eq!(sharing.has_loose_edits(raf), Some(true));

    time::hold(at(40));
    sharing.sees(&[raf, latte], 30, &[]);
    assert_eq!(sharing.has_loose_edits(raf), Some(false));
    sharing.note_an_edit(latte, FILE, at(40));
    sharing.sees(&[raf, latte], 30, &["src/menu.js"]);
    assert_eq!(sharing.has_loose_edits(raf), Some(false), "it is done");
    assert_eq!(sharing.has_loose_edits(latte), Some(true));
    assert_eq!(sharing.edited_by_both(raf, latte).count(), 0);

    sharing.note_an_edit(raf, FILE, at(50));
    assert_eq!(sharing.edited_by_both(raf, latte).count(), 1, "both now");
}

#[test]
fn a_fresh_change_git_has_not_seen_yet_stays() {
    time::hold(at(10));
    let id = SessionId::new();
    let mut sharing = Sharing::default();
    sharing.note_an_edit(id, FILE, at(9));
    sharing.sees(&[id], 0, &[]);
    assert_eq!(sharing.has_loose_edits(id), Some(true));
    time::hold(at(60));
    sharing.sees(&[id], 0, &[]);
    assert_eq!(sharing.has_loose_edits(id), Some(false), "it was undone");
}

#[test]
fn a_change_put_aside_and_taken_back_is_somebodys_again() {
    time::hold(at(10));
    let id = SessionId::new();
    let mut sharing = Sharing::default();
    sharing.note_an_edit(id, FILE, at(10));
    sharing.sees(&[id], 0, &["src/menu.js"]);
    time::hold(at(20));
    sharing.sees(&[id], 0, &[]);
    assert_eq!(sharing.has_loose_edits(id), Some(false), "it is put aside");
    time::hold(at(30));
    sharing.sees(&[id], 25, &["src/menu.js"]);
    assert_eq!(sharing.has_loose_edits(id), Some(true), "it is back");

    time::hold(at(40));
    sharing.sees(&[id], 35, &[]);
    assert_eq!(sharing.has_loose_edits(id), Some(false), "it is committed");
    time::hold(at(50));
    sharing.sees(&[id], 35, &["src/menu.js"]);
    assert_eq!(
        sharing.has_loose_edits(id),
        Some(false),
        "it is not its own"
    );
}

#[test]
fn only_a_change_that_was_seen_and_went_while_its_session_rested_is_taken_back() {
    time::hold(at(10));
    let [undone, hidden, put_aside] = [(); 3].map(|()| SessionId::new());
    let all = [undone, hidden, put_aside];
    let mut sharing = Sharing::default();
    for id in all {
        sharing.note_an_edit(id, FILE, at(10));
        assert!(!sharing.took_every_edit_back(id), "it is there");
    }
    let (both, alone) = ([undone, put_aside], [put_aside]);
    sharing.looks((&both, &alone), &["src/menu.js"]);
    sharing.looks((&[hidden], &[]), &[]);
    time::hold(at(60));
    sharing.looks((&[hidden], &[]), &[]);
    sharing.looks((&both, &alone), &[]);
    assert!(sharing.took_every_edit_back(undone));
    assert!(
        !sharing.took_every_edit_back(hidden),
        "git never showed this file: it may lie there still"
    );
    assert!(
        !sharing.took_every_edit_back(put_aside),
        "the agent put it aside itself, in the middle of its work"
    );

    time::hold(at(70));
    sharing.looks((&[undone], &[]), &["src/menu.js"]);
    assert!(!sharing.took_every_edit_back(undone), "it is back");
}

#[test]
fn a_file_is_the_one_git_shows_only_by_its_whole_path() {
    let gone = HashSet::new();
    let looked = Looked {
        roots: [Path::new(ROOT), Path::new("/real/harbor")],
        dirty: &["src/menu.js"],
        new: &[],
        elsewhere: &Elsewhere::default(),
        committed: None,
        at_work: &[],
        gone_from_disk: &gone,
        a_path_appeared: false,
    };
    for shown in [FILE, "/real/harbor/src/menu.js", "src/menu.js"] {
        assert!(looked.sees(shown).is_some(), "{shown}");
    }
    for another in [
        "/work/harbor/cache/src/menu.js",
        "/work/another/src/menu.js",
        "cache/src/menu.js",
        "/work/harbor/src/menu.json",
    ] {
        assert!(looked.sees(another).is_none(), "{another}");
    }
}

#[test]
fn a_change_thrown_away_does_not_come_back_with_the_next_one() {
    time::hold(at(10));
    let (raf, latte) = (SessionId::new(), SessionId::new());
    let mut sharing = Sharing::default();
    sharing.note_an_edit(raf, FILE, at(10));
    sharing.sees(&[raf, latte], 0, &["src/menu.js"]);
    time::hold(at(20));
    sharing.sees(&[raf, latte], 0, &[]);
    time::hold(at(30));
    sharing.note_an_edit(latte, FILE, at(30));
    sharing.sees(&[raf, latte], 0, &["src/menu.js"]);
    assert_eq!(sharing.has_loose_edits(raf), Some(false));
    assert_eq!(sharing.has_loose_edits(latte), Some(true));
    assert_eq!(sharing.edited_by_both(raf, latte).count(), 0);
}

#[test]
fn after_a_restart_the_last_commit_tells_whose_change_is_left() {
    time::hold(at(1_000));
    let (raf, latte) = (SessionId::new(), SessionId::new());
    let mut sharing = Sharing::default();
    sharing.note_an_edit(raf, FILE, at(10));
    sharing.sees(&[raf, latte], 30, &["src/menu.js"]);
    assert_eq!(sharing.has_loose_edits(raf), Some(true), "it was left out");
    sharing.note_an_edit(latte, FILE, at(40));
    sharing.sees(&[raf, latte], 30, &["src/menu.js"]);
    assert_eq!(sharing.has_loose_edits(raf), Some(false));
    assert_eq!(sharing.has_loose_edits(latte), Some(true));
}

struct Stash {
    made: i64,
    holds: &'static str,
}

impl Sharing {
    fn looks_beside(&mut self, id: SessionId, stash: Option<&Stash>, dirty: &[&str]) {
        let elsewhere = Elsewhere {
            stash: stash.map(|stash| format!("made at {}", stash.made)),
            stash_made_at: stash.map(|stash| at(stash.made).timestamp()),
            stash_holds: stash
                .map(|stash| stash.holds.to_owned())
                .into_iter()
                .collect(),
            head_went: Some("the commit before".to_owned()),
        };
        let gone = HashSet::new();
        let looked = Looked {
            roots: [Path::new(ROOT); 2],
            dirty,
            new: &[],
            elsewhere: &elsewhere,
            committed: Some(at(0).timestamp()),
            at_work: &[],
            gone_from_disk: &gone,
            a_path_appeared: false,
        };
        self.land(&[id], looked);
    }

    fn thrown_away_beside(&mut self, stash: Option<&Stash>, edited_again: Option<i64>) -> bool {
        let id = SessionId::new();
        time::hold(at(10));
        self.note_an_edit(id, FILE, at(10));
        self.looks_beside(id, None, &["src/menu.js"]);
        time::hold(at(40));
        self.looks_beside(id, stash, &["src/menu.js"]);
        if let Some(again) = edited_again {
            self.note_an_edit(id, FILE, at(again));
            self.looks_beside(id, stash, &["src/menu.js"]);
        }
        time::hold(at(60));
        self.looks_beside(id, stash, &[]);
        self.took_every_edit_back(id)
    }
}

#[test]
fn an_edit_thrown_away_is_not_taken_back_while_a_later_stash_holds_its_file() {
    let menu = |made: i64| Stash {
        made,
        holds: "src/menu.js",
    };
    let mut sharing = Sharing::default();
    assert!(sharing.thrown_away_beside(None, None), "no stash at all");
    assert!(
        !sharing.thrown_away_beside(Some(&menu(20)), None),
        "the stash was made after the edit and holds the file"
    );
    assert!(
        sharing.thrown_away_beside(Some(&menu(5)), None),
        "a stash older than the edit cannot hold it"
    );
    let other = Stash {
        made: 20,
        holds: "src/other.js",
    };
    assert!(
        sharing.thrown_away_beside(Some(&other), None),
        "a later stash of another file does not hold it"
    );
    assert!(
        !sharing.thrown_away_beside(Some(&menu(20)), Some(30)),
        "the file lay loose before the stash, whenever it was last written"
    );
}
