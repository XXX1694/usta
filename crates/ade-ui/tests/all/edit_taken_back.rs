use std::process::Command;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, DiffStat, Project, TaskSession, TraceKind, TracePayload};
use ade_ui::ids;
use chrono::TimeDelta;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::collisions::{Desk, edit, stand};
use crate::support::board::label;
use crate::support::repo::{Repo, git, write};
use crate::support::{frame, session, trace, wait_until};

const MENU: &str = "src/menu.js";
const LONG_AGO: &str = "2026-01-01T09:00:00";

fn committed_long_ago(repo: &Repo) {
    repo.git(&["add", "-A"]);
    let commit = Command::new("git")
        .current_dir(&repo.root)
        .args(["commit", "--quiet", "-m", "menu"])
        .env("GIT_AUTHOR_DATE", LONG_AGO)
        .env("GIT_COMMITTER_DATE", LONG_AGO)
        .status();
    assert!(commit.unwrap().success());
}

fn asked(of: &TaskSession) -> BusEvent {
    let text = "Add a cappuccino for 1100".to_owned();
    let said = trace(of, TraceKind::Prompt, &text).with_payload(TracePayload::Text { text });
    BusEvent::Trace(Arc::new(said.finished()))
}

fn edited_a_while_ago(of: &TaskSession) -> BusEvent {
    let BusEvent::Trace(edit) = edit(of, &of.project_root.join(MENU)) else {
        panic!("an edit is a trace");
    };
    let mut edit = (*edit).clone();
    edit.started_at -= TimeDelta::seconds(10);
    edit.finished_at = Some(edit.started_at);
    BusEvent::Trace(Arc::new(edit))
}

fn row_says(desk: &mut Desk<'_>, of: &TaskSession, words: &str) -> bool {
    frame(desk.cx);
    let told = label(desk.cx, ids::sidebar_session(of.id));
    told.is_some_and(|told| told.contains(words))
}

fn waits_for_the_row(desk: &mut Desk<'_>, of: &TaskSession, words: &'static str) {
    let (cockpit, id) = (desk.cockpit.clone(), of.id);
    wait_until(desk.cx, words, |cx: &mut VisualTestContext| {
        cockpit.update(cx, |_, cx| cx.notify());
        frame(cx);
        let told = label(cx, ids::sidebar_session(id));
        told.is_some_and(|told| told.contains(words))
    });
}

#[gpui_kit::test]
fn a_session_whose_only_edit_was_taken_back_holds_no_change(cx: &mut TestAppContext) {
    let repo = Repo::new();
    repo.write(MENU, "tea: 700\n");
    committed_long_ago(&repo);
    let project = Project::new("harbor", &repo.root);
    let cappuccino = session(&project, "Cappuccino", AgentStatus::ReadyForReview);
    let root = cappuccino.project_root.clone();
    let mut desk = stand(project, vec![cappuccino.clone()], Some(repo), cx);
    write(&root, MENU, "tea: 700\ncappuccino: 1100\n");
    desk.hears(vec![asked(&cappuccino), edited_a_while_ago(&cappuccino)]);
    waits_for_the_row(&mut desk, &cappuccino, "Finished, not checked");

    git(&root, &["checkout", "--quiet", "--", MENU]);
    let mut without = cappuccino.clone();
    without.diff = DiffStat::default();
    without.touch();
    desk.hears(vec![BusEvent::Session(Arc::new(without.clone()))]);
    waits_for_the_row(&mut desk, &without, "Answered, no files changed");
    assert!(!row_says(&mut desk, &without, "not checked"));
}
