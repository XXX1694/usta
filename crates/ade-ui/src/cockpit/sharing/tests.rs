use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, Project, Stage, TaskSession, TraceEvent, TraceKind,
    TracePayload,
};
use ade_git::Snapshot;
use chrono::TimeDelta;
use gpui_kit::base::Root;
use gpui_kit::{AppContext as _, Entity, TestAppContext, VisualTestContext};

use super::line_of;
use crate::Shell;
use crate::cockpit::{Cockpit, GitView};

const FOLDER: &str = "/work/harbor";

pub(in crate::cockpit) fn cockpit(
    cx: &mut TestAppContext,
) -> (Entity<Cockpit>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    let built = Rc::new(RefCell::new(None));
    let slot = Rc::clone(&built);
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let shell = cx.new(|cx| Shell::new(None, None, window, cx));
        *slot.borrow_mut() = Some(shell.read(cx).cockpit().clone());
        Root::new(shell, window, cx)
    });
    let cockpit = built.borrow_mut().take().expect("the shell is built");
    (cockpit, cx)
}

fn with_nothing_changed() -> GitView {
    GitView {
        snapshot: Snapshot {
            root: PathBuf::from(FOLDER),
            branch: Some("main".to_owned()),
            head: Some("3f9c2ab".to_owned()),
            committed_at: None,
            elsewhere: ade_git::Elsewhere::default(),
            upstream: None,
            ahead: 0,
            behind: 0,
            files: Vec::new(),
        },
        files: Vec::new(),
        base: Some("main".to_owned()),
        unmerged: 0,
        is_counted: true,
        remote: false,
        server: None,
        repo: None,
        under_way: None,
        merging: None,
        made: Vec::new(),
        earlier: Vec::new(),
    }
}

fn edited_ten_seconds_ago(session: &TaskSession) -> BusEvent {
    let payload = TracePayload::FileEdit {
        path: format!("{FOLDER}/menu.js"),
        diff: String::new(),
        added: 1,
        removed: 0,
    };
    let kind = TraceKind::FileEdit;
    let mut edit = TraceEvent::new(session.id, Stage::Direct, "claude", kind, "menu.js");
    edit.started_at -= TimeDelta::seconds(10);
    BusEvent::Trace(Arc::new(edit.with_payload(payload)))
}

fn holds_loose_work(
    cockpit: &Entity<Cockpit>,
    session: &TaskSession,
    cx: &mut VisualTestContext,
) -> Option<bool> {
    cockpit.read_with(cx, |cockpit, _| cockpit.has_loose_work(session))
}

#[gpui_kit::test]
fn an_edit_that_is_heard_is_somebodys_until_git_has_looked_after_it(cx: &mut TestAppContext) {
    let (cockpit, cx) = cockpit(cx);
    let project = Project::new("harbor", FOLDER);
    let session = TaskSession::new("Add raf", "Do it", FOLDER)
        .with_project(project.id)
        .with_agent_status(AgentStatus::ReadyForReview);
    let known = [
        BusEvent::Project(Arc::new(project)),
        BusEvent::Session(Arc::new(session.clone())),
    ];
    cockpit.update(cx, |cockpit, cx| {
        cockpit.receive(known.into_iter().map(BusRecv::Event).collect(), cx);
        cockpit.show_git(PathBuf::from(FOLDER), with_nothing_changed(), cx);
    });
    assert_eq!(holds_loose_work(&cockpit, &session, cx), None);

    cockpit.update(cx, |cockpit, cx| {
        let heard = BusRecv::Event(edited_ten_seconds_ago(&session));
        cockpit.receive(vec![heard], cx);
    });
    assert_eq!(
        holds_loose_work(&cockpit, &session, cx),
        Some(true),
        "the last look at the folder is older than the edit"
    );

    cockpit.update(cx, |cockpit, _| {
        cockpit.lands_the_edits(Path::new(FOLDER), &with_nothing_changed(), &HashSet::new());
    });
    assert_eq!(
        holds_loose_work(&cockpit, &session, cx),
        Some(false),
        "git looked after the edit and shows nothing of it"
    );
}

#[test]
fn the_first_changed_line_of_a_diff_is_told() {
    let diff = "@@ -10,4 +12,5 @@\n one\n two\n-three\n+3\n four";
    assert_eq!(line_of(diff), Some(14));
    assert_eq!(line_of("@@ -0,0 +1 @@\n+new"), Some(1));
    assert_eq!(line_of("+a whole file"), None);
}
