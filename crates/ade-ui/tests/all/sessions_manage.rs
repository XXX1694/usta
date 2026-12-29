use std::sync::Arc;

use crate::support::kept::{
    ACT, ARCHIVE, DELETE, MENU, RENAME, UNARCHIVE, choose, click, kept, listed, open, turn, unfold,
};
use crate::support::keys::press;
use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, frame, session};
use ade_core::{AgentStatus, BusEvent, SessionId};
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;

const ROOM_CLOSES: usize = 30;

#[gpui_kit::test]
fn earlier_sessions_unfold_from_the_store_a_page_at_a_time(cx: &mut TestAppContext) {
    let kept = kept(20);
    let (shell, cx) = open(cx, &kept, &[]);
    let id = kept.project.id;
    let view = cockpit(&shell, cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.earlier_count(id, false), 20);
        assert_eq!(
            view.state().sessions().len(),
            1,
            "the last one of the project"
        );
    });
    assert!(!listed(cx, kept.ended[0].id));

    unfold(cx, id);

    assert!(listed(cx, kept.ended[0].id));
    assert!(listed(cx, kept.ended[7].id));
    assert!(!listed(cx, kept.ended[8].id));

    turn(cx, ids::earlier_more(id, false));

    assert!(listed(cx, kept.ended[15].id));
    assert!(!listed(cx, kept.ended[16].id));
    view.read_with(cx, |view, _| {
        assert_eq!(view.state().sessions().len(), 1);
    });

    click(cx, ids::sidebar_session(kept.ended[12].id));

    view.read_with(cx, |view, _| {
        assert_eq!(view.shown_session(), Some(kept.ended[12].id));
    });

    unfold(cx, id);

    assert!(!listed(cx, kept.ended[0].id));
}

#[gpui_kit::test]
fn a_name_given_in_the_menu_is_kept_over_what_the_agent_says(cx: &mut TestAppContext) {
    let kept = kept(0);
    let running = session(&kept.project, "First prompt", AgentStatus::Working);
    let (shell, cx) = open(cx, &kept, &[&running]);

    choose(cx, running.id, RENAME);
    cx.update(|window, cx| window.input("  Ledger export  ", cx));
    press(cx, "enter");

    let mut heard = running.clone();
    heard.title = "Status line name".to_owned();
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(heard))]);

    let view = cockpit(&shell, cx);
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.state().session(running.id).unwrap().title,
            "Ledger export"
        );
    });
    let stored = kept.store.session(running.id).unwrap().unwrap();
    assert_eq!(stored.title, "Ledger export");
}

#[gpui_kit::test]
fn delete_asks_first_and_takes_the_session_out_of_the_window_and_the_store(
    cx: &mut TestAppContext,
) {
    let kept = kept(3);
    let (shell, cx) = open(cx, &kept, &[]);
    let (first, second) = (kept.ended[0].id, kept.ended[1].id);
    unfold(cx, kept.project.id);

    choose(cx, second, DELETE);
    press(cx, "escape");

    assert!(kept.store.session(second).unwrap().is_some());

    choose(cx, second, DELETE);
    press(cx, "enter");
    pass(ROOM_CLOSES, cx);

    assert!(kept.store.session(second).unwrap().is_none());
    assert!(!listed(cx, second));
    assert!(listed(cx, first));

    choose(cx, first, DELETE);
    press(cx, "enter");
    pass(ROOM_CLOSES, cx);

    assert!(!listed(cx, first));
    let view = cockpit(&shell, cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.earlier_count(kept.project.id, false), 1);
    });
}

#[gpui_kit::test]
fn a_running_session_is_neither_deleted_nor_archived(cx: &mut TestAppContext) {
    let kept = kept(0);
    let running = session(&kept.project, "Still going", AgentStatus::Working);
    let (shell, cx) = open(cx, &kept, &[&running]);
    let view = cockpit(&shell, cx);

    view.update(cx, |view, cx| {
        view.delete_session(running.id, cx);
        view.archive_session(running.id, true, cx);
    });
    frame(cx);

    let stored = kept.store.session(running.id).unwrap().unwrap();
    assert!(!stored.archived);
    assert!(listed(cx, running.id));
}

#[gpui_kit::test]
fn ending_a_working_session_asks_and_leaves_it_done(cx: &mut TestAppContext) {
    let kept = kept(0);
    let running = session(&kept.project, "Still going", AgentStatus::Working);
    let (shell, cx) = open(cx, &kept, &[&running]);
    let view = cockpit(&shell, cx);

    choose(cx, running.id, ACT);
    cx.update(|window, cx| assert!(window.has_active_dialog(cx)));
    press(cx, "enter");

    view.read_with(cx, |view, _| {
        let session = view.state().session(running.id).unwrap();
        assert_eq!(session.agent_status, AgentStatus::Done);
    });
}

#[gpui_kit::test]
fn an_archived_session_waits_on_its_own_line_and_comes_back(cx: &mut TestAppContext) {
    let kept = kept(3);
    let (shell, cx) = open(cx, &kept, &[]);
    let (id, project) = (kept.ended[1].id, kept.project.id);
    unfold(cx, project);

    choose(cx, id, ARCHIVE);
    pass(ROOM_CLOSES, cx);

    assert!(!listed(cx, id));
    assert!(kept.store.session(id).unwrap().unwrap().archived);
    let view = cockpit(&shell, cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.earlier_count(project, false), 2);
        assert_eq!(view.earlier_count(project, true), 1);
    });

    turn(cx, ids::earlier(project, true));
    choose(cx, id, UNARCHIVE);
    pass(ROOM_CLOSES, cx);

    assert!(!kept.store.session(id).unwrap().unwrap().archived);
    view.read_with(cx, |view, _| {
        assert_eq!(view.earlier_count(project, false), 3);
        assert_eq!(view.earlier_count(project, true), 0);
    });
    assert!(listed(cx, id));
}

#[gpui_kit::test]
fn a_pinned_session_is_listed_once_and_survives_being_outside_the_window(cx: &mut TestAppContext) {
    let kept = kept(4);
    let (shell, cx) = open(cx, &kept, &[]);
    let pinned = kept.ended[3].id;
    let view = cockpit(&shell, cx);
    view.update(cx, |view, cx| {
        view.restore_pins(vec![pinned, SessionId::new()], cx);
    });
    frame(cx);

    view.read_with(cx, |view, _| {
        assert_eq!(view.pinned(), [pinned]);
    });
    unfold(cx, kept.project.id);

    assert!(
        cx.update(|window, _| window.try_find(ids::pill(pinned)).is_some()),
        "it has its pill"
    );
    assert!(
        !listed(cx, pinned),
        "and stands once: not among the earlier ones"
    );
    view.read_with(cx, |view, _| {
        assert_eq!(view.earlier_count(kept.project.id, false), 3);
    });
}

#[gpui_kit::test]
fn the_palette_finds_an_earlier_session_by_its_title(cx: &mut TestAppContext) {
    let kept = kept(12);
    let (shell, cx) = open(cx, &kept, &[]);
    cx.update(|window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        ade_ui::command_palette::open(&cockpit, window, cx);
    });
    frame(cx);

    cx.update(|window, cx| window.input("Old task 11", cx));
    frame(cx);
    press(cx, "enter");

    let view = cockpit(&shell, cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.shown_session(), Some(kept.ended[11].id));
    });
}

#[gpui_kit::test]
fn the_more_button_opens_the_menu_without_opening_the_row(cx: &mut TestAppContext) {
    let kept = kept(0);
    let running = session(&kept.project, "Still going", AgentStatus::Working);
    let (shell, cx) = open(cx, &kept, &[&running]);
    let view = cockpit(&shell, cx);

    for (row, place) in [
        (ids::sidebar_session(running.id), "sidebar"),
        (ids::home_card(running.id), "home"),
    ] {
        if place == "sidebar" {
            crate::support::kept::projects(cx);
        }
        cx.update(|window, cx| window.hover(row, cx));
        frame(cx);
        click(cx, ids::session_more(place, running.id));

        cx.update(|window, _| assert!(window.try_find(MENU).is_some(), "{place}"));
        view.read_with(cx, |view, _| {
            assert_eq!(view.shown_session(), None, "{place}")
        });

        press(cx, "escape");
        crate::support::kept::send_the_projects_away(&shell, cx);
    }
}

#[gpui_kit::test]
fn a_project_that_rests_with_a_session_keeps_its_earlier_ones_out_of_sight(
    cx: &mut TestAppContext,
) {
    let kept = kept(2);
    let resting = session(&kept.project, "Currency picker", AgentStatus::Idle);
    let (shell, cx) = open(cx, &kept, &[&resting]);
    let (project, old) = (kept.project.id, kept.ended[1].id);
    let way = ids::earlier(project, false);
    let shown = |cx: &mut gpui_kit::VisualTestContext| {
        cx.update(|window, _| window.find(way.clone()).visible())
    };
    assert!(listed(cx, resting.id) && !listed(cx, old));
    assert!(!shown(cx), "nothing says Earlier until somebody points");
    cx.update(|window, cx| window.hover(ids::sidebar_project(project), cx));
    frame(cx);
    assert!(shown(cx));

    turn(cx, way.clone());
    assert!(listed(cx, resting.id) && listed(cx, old), "one click");
    click(cx, ids::sidebar_session(old));
    cockpit(&shell, cx).read_with(cx, |view, _| {
        assert_eq!(view.shown_session(), Some(old), "and the second");
    });

    crate::support::kept::projects(cx);
    turn(
        cx,
        ids::sidebar_group(ade_ui::cockpit::GroupKey::Project(project)),
    );
    assert!(!listed(cx, resting.id), "the project folds as a whole");
}
