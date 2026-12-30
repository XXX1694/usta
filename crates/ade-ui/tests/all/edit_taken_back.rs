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
const LONG_AGO: &str = "2026-01-01T09:00:00";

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
    commit_all_at(&repo.root, "menu", LONG_AGO);
    let project = Project::new("harbor", &repo.root);
    let cappuccino = session(&project, "Cappuccino", AgentStatus::ReadyForReview);
    let root = cappuccino.project_root.clone();
    let mut desk = stand(project, vec![cappuccino.clone()], Some(repo), cx);
    write(&root, MENU, "tea: 700\ncappuccino: 1100\n");
    let (cockpit, known) = (desk.cockpit.clone(), cappuccino.clone());
    wait_until(desk.cx, "git to show the edit", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            let git = cockpit.git_of(&known);
            git.is_some_and(|git| git.files.len() == 1)
        })
    });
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

#[gpui_kit::test]
fn an_edit_of_a_file_that_git_does_not_show_is_not_taken_for_undone(cx: &mut TestAppContext) {
    let repo = Repo::new();
    repo.write(".gitignore", ".env.local\n");
    commit_all_at(&repo.root, "what is not for git", LONG_AGO);
    let project = Project::new("harbor", &repo.root);
    let cappuccino = session(&project, "Cappuccino", AgentStatus::ReadyForReview);
    let root = cappuccino.project_root.clone();
    let mut desk = stand(project, vec![cappuccino.clone()], Some(repo), cx);
    write(&root, ".env.local", "PRICE=1100\n");
    let BusEvent::Trace(edit) = edit(&cappuccino, &root.join(".env.local")) else {
        panic!("an edit is a trace");
    };
    let mut edit = (*edit).clone();
    edit.started_at -= TimeDelta::seconds(10);
    edit.finished_at = Some(edit.started_at);
    desk.hears(vec![asked(&cappuccino), BusEvent::Trace(Arc::new(edit))]);
    let mut without = cappuccino.clone();
    without.diff = DiffStat::default();
    without.touch();
    desk.hears(vec![BusEvent::Session(Arc::new(without.clone()))]);
    for stir in ["one", "two"] {
        write(&root, "stir.txt", stir);
        std::fs::remove_file(root.join("stir.txt")).unwrap();
        desk.cockpit
            .update(desk.cx, |cockpit, cx| cockpit.refresh_git(&root, cx));
        waits_for_the_row(&mut desk, &without, "Finished, not checked");
    }
    assert!(root.join(".env.local").exists());
    assert!(!row_says(&mut desk, &without, "no files changed"));
}

fn edited_ten_seconds_ago(of: &TaskSession, file: &str) -> BusEvent {
    let BusEvent::Trace(edit) = edit(of, &of.project_root.join(file)) else {
        panic!("an edit is a trace");
    };
    let mut edit = (*edit).clone();
    edit.started_at -= TimeDelta::seconds(10);
    edit.finished_at = Some(edit.started_at);
    BusEvent::Trace(Arc::new(edit))
}

#[gpui_kit::test]
fn a_hidden_file_of_the_same_name_deeper_is_not_the_file_git_shows(cx: &mut TestAppContext) {
    let hidden = "cache/src/menu.js";
    let repo = Repo::new();
    repo.write(".gitignore", "cache/\n");
    repo.write(MENU, "tea: 700\n");
    commit_all_at(&repo.root, "menu", LONG_AGO);
    let project = Project::new("harbor", &repo.root);
    let cappuccino = session(&project, "Cappuccino", AgentStatus::ReadyForReview);
    let root = cappuccino.project_root.clone();
    let mut desk = stand(project, vec![cappuccino.clone()], Some(repo), cx);
    write(&root, MENU, "tea: 700\ncappuccino: 1100\n");
    write(&root, hidden, "cappuccino: 1100\n");
    let (cockpit, known) = (desk.cockpit.clone(), cappuccino.clone());
    wait_until(desk.cx, "git to show the one edit it can see", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            let git = cockpit.git_of(&known);
            git.is_some_and(|git| git.files.len() == 1)
        })
    });
    desk.hears(vec![
        asked(&cappuccino),
        edited_ten_seconds_ago(&cappuccino, MENU),
        edited_ten_seconds_ago(&cappuccino, hidden),
    ]);
    waits_for_the_row(&mut desk, &cappuccino, "Finished, not checked");

    git(&root, &["checkout", "--quiet", "--", MENU]);
    let mut without = cappuccino.clone();
    without.diff = DiffStat::default();
    without.touch();
    desk.hears(vec![BusEvent::Session(Arc::new(without.clone()))]);
    wait_until(desk.cx, "git to show nothing", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            let git = cockpit.git_of(&known);
            git.is_some_and(|git| git.files.is_empty())
        })
    });
    for stir in ["one", "two"] {
        write(&root, "stir.txt", stir);
        std::fs::remove_file(root.join("stir.txt")).unwrap();
        desk.cockpit
            .update(desk.cx, |cockpit, cx| cockpit.refresh_git(&root, cx));
        waits_for_the_row(&mut desk, &without, "Finished, not checked");
    }
    assert!(root.join(hidden).exists(), "the other edit lies there");
    assert!(!row_says(&mut desk, &without, "no files changed"));
}
