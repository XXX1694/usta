use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, DiffStat, Project, TaskSession, TraceKind, TracePayload};
use ade_ui::ids;
use chrono::TimeDelta;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::collisions::{Desk, edit, stand};
use crate::support::board::label;
use crate::support::repo::{Repo, commit_all_at, git, write};
use crate::support::{frame, session, trace, wait_until};

const MENU: &str = "src/menu.js";
const NOTES: &str = "notes/cappuccino.md";
const LONG_AGO: &str = "2026-01-01T09:00:00";
const LIVES_ON: &str = "Finished, not checked";
const NOTHING_LEFT: &str = "Answered, no files changed";

struct Edited<'a> {
    desk: Desk<'a>,
    root: PathBuf,
    of: TaskSession,
}

fn said(of: &TaskSession, file: &str) -> Vec<BusEvent> {
    let text = "Add a cappuccino for 1100".to_owned();
    let asked = trace(of, TraceKind::Prompt, &text).with_payload(TracePayload::Text { text });
    let BusEvent::Trace(edit) = edit(of, &of.project_root.join(file)) else {
        panic!("an edit is a trace");
    };
    let mut edit = (*edit).clone();
    edit.started_at -= TimeDelta::seconds(10);
    edit.finished_at = Some(edit.started_at);
    let asked = BusEvent::Trace(Arc::new(asked.finished()));
    vec![asked, BusEvent::Trace(Arc::new(edit))]
}

fn edited<'a>(file: &str, cx: &'a mut TestAppContext) -> Edited<'a> {
    let repo = Repo::new();
    repo.write(MENU, "tea: 700\n");
    commit_all_at(&repo.root, "menu", LONG_AGO);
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
    fn waits_for_git_to_show(&mut self, files: usize) {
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
        label(self.desk.cx, ids::sidebar_session(self.of.id)).unwrap_or_default()
    }

    fn waits_for_the_row(&mut self, words: &'static str) {
        let (cockpit, id) = (self.desk.cockpit.clone(), self.of.id);
        wait_until(self.desk.cx, words, |cx: &mut VisualTestContext| {
            cockpit.update(cx, |_, cx| cx.notify());
            frame(cx);
            let told = label(cx, ids::sidebar_session(id));
            told.is_some_and(|told| told.contains(words))
        });
    }

    fn holds_loose_work(&mut self) -> Option<bool> {
        let (cockpit, known) = (self.desk.cockpit.clone(), self.of.clone());
        cockpit.read_with(self.desk.cx, |cockpit, _| cockpit.has_loose_work(&known))
    }

    fn is_out_of_sight(&mut self) {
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

    fn says_that_the_work_lives_on(&mut self) {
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
fn everything_thrown_away_by_the_person_holds_no_change(cx: &mut TestAppContext) {
    let mut seen = edited(MENU, cx);

    git(&seen.root, &["reset", "--quiet", "--hard"]);
    seen.is_out_of_sight();

    seen.waits_for_the_row(NOTHING_LEFT);
    let told = seen.row();
    assert!(!told.contains("not checked"), "{told}");
}
