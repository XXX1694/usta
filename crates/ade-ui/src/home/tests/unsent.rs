use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, DiffStat, TaskSession};
use ade_git::Snapshot;
use gpui_kit::TestAppContext;
use gpui_kit::component::WindowExt as _;

use super::stands::asked_for;
use super::{Desk, RESTED, desk, edited, told};
use crate::cockpit::{CenterView, GitView, PanelTab};
use crate::evidence::tests::proof;
use crate::ids;

fn proven(session: &TaskSession) -> BusEvent {
    let mut proof = proof("src/total.rs", true, false);
    proof.session_id = session.id;
    BusEvent::Proof(Arc::new(proof))
}

fn on_a_branch_the_server_lacks(session: &TaskSession) -> GitView {
    GitView {
        snapshot: Snapshot {
            root: session.project_root.clone(),
            branch: Some("feature/total".to_owned()),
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
        unmerged: 1,
        is_counted: true,
        remote: true,
        server: Some("GitHub"),
        repo: None,
        under_way: None,
        merging: None,
        made: Vec::new(),
        earlier: Vec::new(),
    }
}

fn checked_and_not_sent(desk: &mut Desk<'_>) -> TaskSession {
    let mut done = desk.session("Widget timeline", AgentStatus::ReadyForReview);
    done.diff = DiffStat {
        added: 46,
        removed: 9,
        files: 2,
    };
    desk.hears(vec![
        told(&done),
        asked_for(&done, "Refresh it"),
        edited(&done),
        proven(&done),
    ]);
    let view = on_a_branch_the_server_lacks(&done);
    let cockpit = desk
        .shell
        .read_with(desk.cx, |shell, _| shell.cockpit().clone());
    cockpit.update(desk.cx, |cockpit, cx| {
        cockpit.show_git(done.project_root.clone(), view, cx);
    });
    desk.pass(RESTED);
    done
}

#[gpui_kit::test]
fn checked_work_that_was_not_sent_is_named_and_one_press_leads_to_sending_it(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(cx);
    let done = checked_and_not_sent(&mut desk);
    assert_eq!(desk.row_words(done.id), "Widget timeline|Not sent");
    assert_eq!(desk.sentence(), "Widget timeline is not sent.");

    desk.click(ids::home_review(done.id));
    let cockpit = desk
        .shell
        .read_with(desk.cx, |shell, _| shell.cockpit().clone());
    cockpit.read_with(desk.cx, |cockpit, _| {
        assert_eq!(cockpit.view(), CenterView::Session);
        assert_eq!(cockpit.panel_tab(), PanelTab::Changes);
    });
    assert_eq!(desk.told(), None, "nothing was sent by itself");
    let asks = desk.cx.update(|window, cx| window.has_active_dialog(cx));
    assert!(asks, "the press that says Push asks at once where to");
}
