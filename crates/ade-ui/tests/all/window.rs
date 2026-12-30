use std::sync::Arc;

use ade_core::{BusEvent, TraceKind, TracePayload};
use ade_ui::cockpit::{CenterView, GroupKey, PanelTab};
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use crate::support::kept::{call_the_projects, send_the_projects_away};
use crate::support::wakeups::pass;
use crate::support::{feed, frame, open, open_session, trace, world};

const UNFOLDED: usize = 30;

#[gpui_kit::test]
fn home_shows_a_card_per_session_and_opens_one_on_click(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, ready, events) = world();
    feed(&shell, cx, events);

    cx.update(|window, _| {
        assert!(window.find(ids::home_card(running.id)).visible());
        assert!(window.find(ids::home_card(ready.id)).visible());
        assert!(window.try_find(ids::COMPOSER).is_none());
    });

    cx.update(|window, cx| window.click(ids::home_card(running.id), cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        let cockpit = shell.cockpit().read(cx);
        assert_eq!(cockpit.view(), CenterView::Session);
        assert_eq!(cockpit.selected(), Some(running.id));
    });
    cx.update(|window, _| {
        assert!(window.find(ids::COMPOSER).visible());
        assert!(window.find(ids::TASKS_TOGGLE).visible());
        assert!(window.try_find(ids::TASKS_LIST).is_none());
        assert!(window.try_find(ids::home_card(ready.id)).is_none());
    });

    cx.update(|window, cx| window.click(ids::STRIP_HOME, cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert_eq!(shell.cockpit().read(cx).view(), CenterView::Home);
    });
}

#[gpui_kit::test]
fn review_opens_the_session_with_the_changes_panel(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, _, ready, mut events) = world();
    let edit = trace(&ready, TraceKind::FileEdit, "lib/trip/picker.dart")
        .with_payload(TracePayload::FileEdit {
            path: "lib/trip/picker.dart".to_owned(),
            added: 12,
            removed: 3,
            diff: "@@ -1,3 +1,12 @@\n-old\n+new".to_owned(),
        })
        .finished();
    events.push(BusEvent::Trace(Arc::new(edit)));
    feed(&shell, cx, events);

    cx.update(|window, cx| window.hover(ids::home_card(ready.id), cx));
    frame(cx);
    cx.update(|window, cx| window.click(ids::home_review(ready.id), cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        let cockpit = shell.cockpit().read(cx);
        assert_eq!(cockpit.selected(), Some(ready.id));
        assert_eq!(cockpit.panel_tab(), PanelTab::Changes);
        assert!(
            !shell
                .panel()
                .read(cx)
                .has_viewed(ready.id, "lib/trip/picker.dart")
        );
    });

    cx.update(|window, cx| {
        assert!(
            window
                .find(ids::changed_file("lib/trip/picker.dart"))
                .visible()
        );
        assert!(window.try_find(ids::CHANGES_COMMIT).is_none());
        window.click(ids::viewed("lib/trip/picker.dart"), cx);
    });
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert!(
            shell
                .panel()
                .read(cx)
                .has_viewed(ready.id, "lib/trip/picker.dart")
        );
    });

    cx.update(|window, cx| window.within(ids::PANEL_TABS).click(1usize, cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert_eq!(shell.cockpit().read(cx).panel_tab(), PanelTab::Preview);
    });

    cx.update(|window, cx| window.click(ids::SESSION_PANEL_TOGGLE, cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert!(shell.cockpit().read(cx).panel_collapsed());
    });
    cx.update(|window, _| assert!(window.try_find(ids::PANEL_TABS).is_none()));
}

#[gpui_kit::test]
fn a_tool_row_expands_inline_and_collapses_again(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, mut events) = world();
    let prompt = trace(&running, TraceKind::Prompt, "Add biometric unlock").finished();
    let command = trace(&running, TraceKind::Command, "flutter test")
        .with_payload(TracePayload::Command {
            command: "flutter test".to_owned(),
            exit_code: Some(0),
            output: "All tests passed!".to_owned(),
        })
        .finished();
    let row = command.id;
    events.push(BusEvent::Trace(Arc::new(prompt)));
    events.push(BusEvent::Trace(Arc::new(command)));
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);

    shell.read_with(cx, |shell, cx| {
        assert_eq!(shell.session().read(cx).row_count(), 2);
    });
    cx.update(|window, cx| {
        assert!(window.find(ids::timeline_row(row)).visible());
        assert!(window.try_find(ids::timeline_detail(row)).is_none());
        window.click(ids::timeline_row(row), cx);
    });
    pass(UNFOLDED, cx);
    cx.update(|window, cx| {
        assert!(window.find(ids::timeline_detail(row)).visible());
        window.click(ids::timeline_row(row), cx);
    });
    pass(UNFOLDED, cx);
    cx.update(|window, _| assert!(window.try_find(ids::timeline_detail(row)).is_none()));

    let later = trace(&running, TraceKind::Message, "All green.").finished();
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(later))]);
    shell.read_with(cx, |shell, cx| {
        assert_eq!(shell.session().read(cx).row_count(), 3);
    });
}

#[gpui_kit::test]
fn the_strip_lists_the_sessions_a_project_folds_its_own_and_a_pin_goes_first(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let (harbor, running, ready, events) = world();
    feed(&shell, cx, events);

    cx.update(|window, _| {
        assert!(window.find(ids::pill(running.id)).visible());
        assert!(window.find(ids::pill(ready.id)).visible());
        let (first, second) = (
            window.find(ids::pill(running.id)).bounds(),
            window.find(ids::pill(ready.id)).bounds(),
        );
        assert!(first.left() < second.left(), "who works before who rests");
    });
    call_the_projects(&shell, cx);
    cx.update(|window, cx| {
        assert!(window.find(ids::sidebar_session(running.id)).visible());
        assert!(window.find(ids::sidebar_session(ready.id)).visible());
        window.click(ids::sidebar_group(GroupKey::Project(harbor.id)), cx);
    });
    pass(UNFOLDED, cx);
    shell.read_with(cx, |shell, cx| {
        let list = shell.sidebar().read(cx);
        assert!(list.is_collapsed(GroupKey::Project(harbor.id)));
    });
    cx.update(|window, _| {
        assert!(window.try_find(ids::sidebar_session(running.id)).is_none());
        assert!(
            window
                .find(ids::sidebar_group(GroupKey::Project(harbor.id)))
                .visible()
        );
        assert!(
            window.find(ids::pill(running.id)).visible(),
            "its pill stays"
        );
    });
    send_the_projects_away(&shell, cx);
    cx.update(|window, cx| window.click(ids::pill(ready.id), cx));
    frame(cx);

    cx.update(|window, cx| window.click(ids::SESSION_PIN, cx));
    pass(UNFOLDED, cx);
    shell.read_with(cx, |shell, cx| {
        assert!(shell.cockpit().read(cx).is_pinned(ready.id));
    });
    cx.update(|window, _| {
        let (pinned, other) = (
            window.find(ids::pill(ready.id)).bounds(),
            window.find(ids::pill(running.id)).bounds(),
        );
        assert!(pinned.left() < other.left(), "the pinned one goes first");
    });
}
