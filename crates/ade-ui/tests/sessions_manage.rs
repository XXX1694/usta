#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, EventBus, Project, SessionId, Store, TaskSession, time};
use ade_ui::Shell;
use ade_ui::ids;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use support::{cockpit, feed, frame, open_on, project, session};

const MENU: &str = "popup-menu";
const RENAME: usize = 0;
const ACT: usize = 3;
const ARCHIVE: usize = 4;
const DELETE: usize = 6;
const UNARCHIVE: usize = 3;

struct Kept {
    _folder: tempfile::TempDir,
    store: Arc<Store>,
    project: Project,
    ended: Vec<TaskSession>,
}

fn kept(count: usize) -> Kept {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    let harbor = project("harbor_app");
    store.upsert_project(&harbor).unwrap();
    let ended: Vec<TaskSession> = (0..count)
        .map(|age| {
            let mut ended = session(&harbor, &format!("Old task {age}"), AgentStatus::Done);
            ended.updated_at = time::now() - chrono::Duration::hours(age as i64 + 1);
            store.upsert_session(&ended).unwrap();
            ended
        })
        .collect();
    Kept {
        _folder: folder,
        store: Arc::new(store),
        project: harbor,
        ended,
    }
}

fn open<'a>(
    cx: &'a mut TestAppContext,
    kept: &Kept,
    live: &[&TaskSession],
) -> (Entity<Shell>, &'a mut VisualTestContext) {
    let bus = EventBus::new(64);
    let (shell, cx) = open_on(cx, &bus);
    let view = cockpit(&shell, cx);
    view.update(cx, |view, cx| view.use_store(kept.store.clone(), cx));
    let mut events = vec![BusEvent::Project(Arc::new(kept.project.clone()))];
    for session in live {
        kept.store.upsert_session(session).unwrap();
        events.push(BusEvent::Session(Arc::new((*session).clone())));
    }
    feed(&shell, cx, events);
    view.update(cx, |view, cx| view.use_store(kept.store.clone(), cx));
    frame(cx);
    (shell, cx)
}

fn click(cx: &mut VisualTestContext, id: gpui_kit::ElementId) {
    cx.update(|window, cx| window.click(id, cx));
    frame(cx);
}

fn choose(cx: &mut VisualTestContext, row: SessionId, item: usize) {
    cx.update(|window, cx| window.right_click(ids::sidebar_session(row), cx));
    frame(cx);
    cx.update(|window, cx| window.within(MENU).click(item, cx));
    frame(cx);
}

fn press(cx: &mut VisualTestContext, key: &str) {
    cx.update(|window, cx| window.press(key, cx));
    frame(cx);
}

fn listed(cx: &mut VisualTestContext, id: SessionId) -> bool {
    cx.update(|window, _| window.try_find(ids::sidebar_session(id)).is_some())
}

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

    click(cx, ids::earlier(id, false));

    assert!(listed(cx, kept.ended[0].id));
    assert!(listed(cx, kept.ended[7].id));
    assert!(!listed(cx, kept.ended[8].id));

    click(cx, ids::earlier_more(id, false));

    assert!(listed(cx, kept.ended[15].id));
    assert!(!listed(cx, kept.ended[16].id));
    view.read_with(cx, |view, _| {
        assert_eq!(view.state().sessions().len(), 1);
    });

    click(cx, ids::sidebar_session(kept.ended[12].id));

    view.read_with(cx, |view, _| {
        assert_eq!(view.shown_session(), Some(kept.ended[12].id));
    });

    click(cx, ids::earlier(id, false));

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
    click(cx, ids::earlier(kept.project.id, false));

    choose(cx, second, DELETE);
    press(cx, "escape");

    assert!(kept.store.session(second).unwrap().is_some());

    choose(cx, second, DELETE);
    press(cx, "enter");

    assert!(kept.store.session(second).unwrap().is_none());
    assert!(!listed(cx, second));
    assert!(listed(cx, first));

    choose(cx, first, DELETE);
    press(cx, "enter");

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
    click(cx, ids::earlier(project, false));

    choose(cx, id, ARCHIVE);

    assert!(!listed(cx, id));
    assert!(kept.store.session(id).unwrap().unwrap().archived);
    let view = cockpit(&shell, cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.earlier_count(project, false), 2);
        assert_eq!(view.earlier_count(project, true), 1);
    });

    click(cx, ids::earlier(project, true));
    choose(cx, id, UNARCHIVE);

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
    click(cx, ids::earlier(kept.project.id, false));

    assert!(listed(cx, pinned));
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
        cx.update(|window, cx| window.hover(row, cx));
        frame(cx);
        click(cx, ids::session_more(place, running.id));

        cx.update(|window, _| assert!(window.try_find(MENU).is_some(), "{place}"));
        view.read_with(cx, |view, _| {
            assert_eq!(view.shown_session(), None, "{place}")
        });

        press(cx, "escape");
    }
}
