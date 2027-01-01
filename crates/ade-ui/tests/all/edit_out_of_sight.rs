use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, DiffStat, Project, TaskSession, TraceKind, TracePayload, time,
};
use ade_ui::ids;
use chrono::TimeDelta;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::collisions::{Desk, edit, stand};
use crate::support::board::label;
use crate::support::repo::{Repo, asked, commit_all_at, git, write};
use crate::support::{frame, session, trace, wait_until};

pub(crate) const MENU: &str = "src/menu.js";
const NOTES: &str = "notes/cappuccino.md";
const LONG_AGO: &str = "2026-01-01T09:00:00";
const LIVES_ON: &str = "Finished, not checked";
pub(crate) const NOTHING_LEFT: &str = "Answered, no files changed";

pub(crate) struct Edited<'a> {
    pub(crate) desk: Desk<'a>,
    pub(crate) root: PathBuf,
    pub(crate) of: TaskSession,
}

fn said_at(of: &TaskSession, file: &str, ago: TimeDelta) -> Vec<BusEvent> {
    let text = "Add a cappuccino for 1100".to_owned();
    let asked = trace(of, TraceKind::Prompt, &text).with_payload(TracePayload::Text { text });
    let BusEvent::Trace(edit) = edit(of, &of.project_root.join(file)) else {
        panic!("an edit is a trace");
    };
    let mut edit = (*edit).clone();
    edit.started_at -= ago;
    edit.finished_at = Some(edit.started_at);
    let asked = BusEvent::Trace(Arc::new(asked.finished()));
    vec![asked, BusEvent::Trace(Arc::new(edit))]
}

pub(crate) fn stashes(root: &Path, ago: TimeDelta, what: &[&str]) {
    let dated = format!("{} +0000", (time::now() - ago).timestamp());
    let mut stash = asked(root, &[&["stash", "push", "--quiet"], what].concat());
    let stash = stash
        .env("GIT_AUTHOR_DATE", &dated)
        .env("GIT_COMMITTER_DATE", &dated);
    let made = stash.output().unwrap();
    assert!(made.status.success(), "the stash was not made");
}

fn said(of: &TaskSession, file: &str) -> Vec<BusEvent> {
    said_at(of, file, TimeDelta::seconds(10))
}

fn with_a_menu() -> Repo {
    let repo = Repo::new();
    repo.write(MENU, "tea: 700\n");
    commit_all_at(&repo.root, "menu", LONG_AGO);
    repo
}

pub(crate) fn edited<'a>(file: &str, cx: &'a mut TestAppContext) -> Edited<'a> {
    edited_in(with_a_menu(), file, cx)
}

fn edited_in<'a>(repo: Repo, file: &str, cx: &'a mut TestAppContext) -> Edited<'a> {
    let project = Project::new("harbor", &repo.root);
    let of = session(&project, "Cappuccino", AgentStatus::ReadyForReview);
    let root = of.project_root.clone();
    let desk = stand(project, vec![of.clone()], Some(repo), cx);
    write(&root, file, "tea: 700\ncappuccino: 1100\n");
    let mut seen = Edited { desk, root, of };
    seen.waits_for_git_to_show(1);
    seen.desk.hears(said(&seen.of, file));
    seen.waits_for_the_row(LIVES_ON);
    seen
}

impl Edited<'_> {
    pub(crate) fn waits_for_git_to_show(&mut self, files: usize) {
        let (cockpit, known) = (self.desk.cockpit.clone(), self.of.clone());
        wait_until(self.desk.cx, "git to be read", |cx| {
            cockpit.read_with(cx, |cockpit, _| {
                let git = cockpit.git_of(&known);
                git.is_some_and(|git| git.files.len() == files)
            })
        });
    }

    fn row(&mut self) -> String {
        frame(self.desk.cx);
        label(self.desk.cx, ids::pill(self.of.id)).unwrap_or_default()
    }

    pub(crate) fn waits_for_the_row(&mut self, words: &'static str) {
        let (cockpit, id) = (self.desk.cockpit.clone(), self.of.id);
        wait_until(self.desk.cx, words, |cx: &mut VisualTestContext| {
            cockpit.update(cx, |_, cx| cx.notify());
            frame(cx);
            let told = label(cx, ids::pill(id));
            told.is_some_and(|told| told.contains(words))
        });
    }

    pub(crate) fn holds_loose_work(&mut self) -> Option<bool> {
        let (cockpit, known) = (self.desk.cockpit.clone(), self.of.clone());
        cockpit.read_with(self.desk.cx, |cockpit, _| cockpit.has_loose_work(&known))
    }

    pub(crate) fn is_out_of_sight(&mut self) {
        assert_eq!(self.holds_loose_work(), Some(true), "git shows the edit");
        self.of.diff = DiffStat::default();
        self.of.touch();
        let told = BusEvent::Session(Arc::new(self.of.clone()));
        self.desk.hears(vec![told]);
        let (cockpit, known) = (self.desk.cockpit.clone(), self.of.clone());
        wait_until(self.desk.cx, "git to look after the change", |cx| {
            cockpit.read_with(cx, |cockpit, _| {
                cockpit.has_loose_work(&known) == Some(false)
            })
        });
        self.waits_for_git_to_show(0);
    }

    pub(crate) fn sees_the_edit_beside_a_stash(&mut self) {
        let (cockpit, known) = (self.desk.cockpit.clone(), self.of.clone());
        wait_until(self.desk.cx, "a look at the stash", |cx| {
            cockpit.update(cx, |cockpit, cx| {
                cockpit.refresh_git(&known.project_root, cx);
                let git = cockpit.git_of(&known);
                git.is_some_and(|git| {
                    let beside = &git.snapshot.elsewhere;
                    git.files.len() == 1 && beside.stash.is_some() && beside.head_went.is_some()
                })
            })
        });
    }

    pub(crate) fn says_that_the_work_lives_on(&mut self) {
        let cockpit = self.desk.cockpit.clone();
        cockpit.update(self.desk.cx, |_, cx| cx.notify());
        let told = self.row();
        assert!(told.contains(LIVES_ON), "{told}");
        assert!(!told.contains("no files changed"), "{told}");
    }
}

#[gpui_kit::test]
fn an_edit_that_went_into_the_stash_is_not_taken_for_undone(cx: &mut TestAppContext) {
    let mut seen = edited(MENU, cx);

    git(&seen.root, &["stash", "--quiet"]);
    seen.is_out_of_sight();

    seen.says_that_the_work_lives_on();
    assert_eq!(git(&seen.root, &["stash", "list"]).lines().count(), 1);
}

#[gpui_kit::test]
fn an_edit_thrown_away_beside_an_older_stash_of_its_file_holds_no_change(cx: &mut TestAppContext) {
    let repo = with_a_menu();
    repo.write(MENU, "tea: 800\n");
    stashes(&repo.root, TimeDelta::hours(1), &[]);
    let mut seen = edited_in(repo, MENU, cx);
    seen.sees_the_edit_beside_a_stash();

    git(&seen.root, &["checkout", "--quiet", "--", MENU]);
    seen.is_out_of_sight();

    seen.waits_for_the_row(NOTHING_LEFT);
    let kept = git(&seen.root, &["stash", "show", "-p"]);
    assert!(
        kept.contains("800") && !kept.contains("cappuccino"),
        "{kept}"
    );
}

#[gpui_kit::test]
fn an_edit_committed_on_another_branch_is_not_taken_for_undone(cx: &mut TestAppContext) {
    let mut seen = edited(MENU, cx);

    git(&seen.root, &["checkout", "--quiet", "-b", "aside"]);
    git(&seen.root, &["commit", "--quiet", "-am", "a cappuccino"]);
    git(&seen.root, &["checkout", "--quiet", "main"]);
    seen.is_out_of_sight();

    seen.says_that_the_work_lives_on();
    let kept = git(&seen.root, &["show", &format!("aside:{MENU}")]);
    assert!(
        kept.contains("cappuccino"),
        "the work is on the other branch"
    );
}

#[gpui_kit::test]
fn a_new_file_hidden_from_git_is_not_taken_for_undone(cx: &mut TestAppContext) {
    let mut seen = edited(NOTES, cx);

    write(&seen.root, ".git/info/exclude", "notes/\n");
    seen.is_out_of_sight();

    seen.says_that_the_work_lives_on();
    assert!(seen.root.join(NOTES).exists(), "the file lies there");
}

#[gpui_kit::test]
fn a_new_file_deleted_by_hand_holds_no_change(cx: &mut TestAppContext) {
    let mut seen = edited(NOTES, cx);

    std::fs::remove_file(seen.root.join(NOTES)).unwrap();
    seen.is_out_of_sight();

    seen.waits_for_the_row(NOTHING_LEFT);
    let told = seen.row();
    assert!(!told.contains("not checked"), "{told}");
    assert!(!seen.root.join(NOTES).exists());
}

#[gpui_kit::test]
fn a_new_file_renamed_by_hand_is_not_taken_for_undone(cx: &mut TestAppContext) {
    let mut seen = edited(NOTES, cx);

    let moved = seen.root.join("notes/latte.md");
    std::fs::rename(seen.root.join(NOTES), &moved).unwrap();
    assert_eq!(
        seen.holds_loose_work(),
        Some(true),
        "git still shows the edit"
    );
    seen.of.diff = DiffStat::default();
    seen.of.touch();
    let told = BusEvent::Session(Arc::new(seen.of.clone()));
    seen.desk.hears(vec![told]);
    let (cockpit, known) = (seen.desk.cockpit.clone(), seen.of.clone());
    wait_until(seen.desk.cx, "git to look after the rename", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit.has_loose_work(&known) == Some(false)
                && cockpit
                    .git_of(&known)
                    .is_some_and(|git| git.files.iter().any(|file| file.path.ends_with("latte.md")))
        })
    });

    seen.says_that_the_work_lives_on();
    assert!(moved.exists(), "the work lies under another name");
    assert!(!seen.root.join(NOTES).exists());
}

#[gpui_kit::test]
fn a_new_file_moved_onto_a_tracked_path_is_not_taken_for_undone(cx: &mut TestAppContext) {
    let mut seen = edited(NOTES, cx);

    std::fs::rename(seen.root.join(NOTES), seen.root.join(MENU)).unwrap();
    seen.of.diff = DiffStat::default();
    seen.of.touch();
    seen.desk
        .hears(vec![BusEvent::Session(Arc::new(seen.of.clone()))]);
    let (cockpit, known) = (seen.desk.cockpit.clone(), seen.of.clone());
    wait_until(seen.desk.cx, "git to show the tracked path changed", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit.has_loose_work(&known) == Some(false)
                && cockpit
                    .git_of(&known)
                    .is_some_and(|git| git.files.iter().any(|file| file.path == MENU))
        })
    });

    seen.says_that_the_work_lives_on();
    assert!(seen.root.join(MENU).exists());
    assert!(!seen.root.join(NOTES).exists());
}

#[gpui_kit::test]
fn a_new_file_deleted_before_git_could_be_sure_is_taken_back_later(cx: &mut TestAppContext) {
    let start = time::now();
    time::hold(start);
    let repo = Repo::new();
    repo.write(MENU, "tea: 700\n");
    commit_all_at(&repo.root, "menu", LONG_AGO);
    let project = Project::new("harbor", &repo.root);
    let of = session(&project, "Cappuccino", AgentStatus::ReadyForReview);
    let root = of.project_root.clone();
    let desk = stand(project, vec![of.clone()], Some(repo), cx);
    write(&root, NOTES, "tea: 700\ncappuccino: 1100\n");
    let mut seen = Edited { desk, root, of };
    seen.waits_for_git_to_show(1);
    seen.desk
        .hears(said_at(&seen.of, NOTES, TimeDelta::seconds(0)));
    seen.waits_for_the_row(LIVES_ON);

    std::fs::remove_file(seen.root.join(NOTES)).unwrap();
    let (cockpit, known) = (seen.desk.cockpit.clone(), seen.of.clone());
    cockpit.update(seen.desk.cx, |cockpit, cx| {
        cockpit.refresh_git(&known.project_root, cx);
    });
    wait_until(seen.desk.cx, "git to drop the new file", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .git_of(&known)
                .is_some_and(|git| git.files.is_empty())
        })
    });
    assert_eq!(
        seen.holds_loose_work(),
        Some(true),
        "git may still be behind the edit"
    );

    time::hold(start + TimeDelta::seconds(10));
    cockpit.update(seen.desk.cx, |cockpit, cx| {
        cockpit.refresh_git(&known.project_root, cx);
    });
    seen.waits_for_the_row(NOTHING_LEFT);
}

#[gpui_kit::test]
fn everything_thrown_away_by_the_person_holds_no_change(cx: &mut TestAppContext) {
    let mut seen = edited(MENU, cx);

    git(&seen.root, &["reset", "--quiet", "--hard"]);
    seen.is_out_of_sight();

    seen.waits_for_the_row(NOTHING_LEFT);
    let told = seen.row();
    assert!(!told.contains("not checked"), "{told}");
}
