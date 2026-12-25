use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, Prefs, SessionId, TaskSession};
use ade_ui::cockpit::Cockpit;
use ade_ui::prefs::{self, Loaded, SAVE_DELAY};
use ade_ui::tips::{self, Tip};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::agent::permission;
use crate::support::keys::{bind, press};
use crate::support::{feed, frame, open, open_session, project, session};

const GONE: Duration = Duration::from_millis(900);

struct Set<'a> {
    cockpit: Entity<Cockpit>,
    asking: TaskSession,
    other: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn set(cx: &mut TestAppContext) -> Set<'_> {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let cockpit = bind(&shell, cx);
    cx.update(|_, cx| tips::begin(cx));
    let harbor = project("harbor_app");
    let asking = session(&harbor, "Asks to run", AgentStatus::NeedsYou);
    let other = session(&harbor, "Asks too", AgentStatus::NeedsYou);
    let mut events = vec![BusEvent::Project(Arc::new(harbor))];
    events.extend([&asking, &other].map(|it| BusEvent::Session(Arc::new(it.clone()))));
    feed(&shell, cx, events);
    opens(&shell, asking.id, cx);
    permission(&shell, asking.id, cx);
    settles(cx);
    Set {
        cockpit,
        asking,
        other,
        cx,
    }
}

fn opens(shell: &Entity<Shell>, id: SessionId, cx: &mut VisualTestContext) {
    open_session(shell, cx, id);
    settles(cx);
}

fn settles(cx: &mut VisualTestContext) {
    frame(cx);
    cx.executor().advance_clock(GONE);
    frame(cx);
}

fn shown(cx: &mut VisualTestContext) -> Vec<&'static str> {
    cx.update(|window, _| {
        let all = Tip::ALL.map(Tip::name).into_iter();
        all.filter(|name| window.try_find(ids::tip(name)).is_some())
            .collect()
    })
}

fn click(id: impl Into<ElementId>, cx: &mut VisualTestContext) {
    let id = id.into();
    cx.update(|window, cx| window.click(id, cx));
    settles(cx);
}

#[gpui_kit::test]
fn one_hint_at_a_time_and_each_only_once(cx: &mut TestAppContext) {
    let set = set(cx);
    assert_eq!(shown(set.cx), ["answer"], "two are possible, one is shown");
    click(ids::tip_close("answer"), set.cx);
    assert_eq!(shown(set.cx), ["next-needs-you"]);

    press(set.cx, "cmd-shift-a");
    settles(set.cx);
    let now = set
        .cockpit
        .read_with(set.cx, |cockpit, _| cockpit.shown_session());
    assert_eq!(now, Some(set.other.id));
    assert!(shown(set.cx).is_empty(), "the deed itself puts it out");
    set.cockpit.update(set.cx, |cockpit, cx| {
        cockpit.open_session(set.asking.id, cx)
    });
    settles(set.cx);
    assert!(shown(set.cx).is_empty(), "and neither comes back");
}

#[gpui_kit::test]
fn a_hint_that_was_seen_stays_away_after_a_restart(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    let set = set(cx);
    let loaded = Loaded::read(Some(file.clone()));
    set.cx.update(|_, cx| prefs::install(loaded, cx));
    settles(set.cx);
    click(ids::tip_close("answer"), set.cx);
    set.cx.executor().advance_clock(SAVE_DELAY);
    set.cx.run_until_parked();

    assert!(Prefs::load(&file).unwrap().hints.is_over("answer"));
    let again = Loaded::read(Some(file));
    set.cx.update(|_, cx| prefs::install(again, cx));
    settles(set.cx);
    assert_eq!(shown(set.cx), ["next-needs-you"]);
}

#[gpui_kit::test]
fn who_closes_two_in_a_row_sees_no_more_until_asking(cx: &mut TestAppContext) {
    let set = set(cx);
    click(ids::tip_close("answer"), set.cx);
    click(ids::tip_close("next-needs-you"), set.cx);
    let over = set.cx.update(|_, cx| {
        let hints = prefs::read(cx).hints.clone();
        Tip::ALL.map(|tip| hints.is_over(tip.name()))
    });
    assert_eq!(over, [true; 4]);

    set.cx.simulate_resize(size(px(1440.), px(4_000.)));
    press(set.cx, "cmd-,");
    click(ids::SETTINGS_HINTS, set.cx);
    set.cockpit.update(set.cx, |cockpit, cx| {
        cockpit.open_session(set.asking.id, cx)
    });
    settles(set.cx);
    assert_eq!(shown(set.cx), ["answer"]);
}

#[gpui_kit::test]
fn a_demo_and_a_window_that_did_not_ask_show_no_hints(cx: &mut TestAppContext) {
    let set = set(cx);
    set.cx.update(|window, cx| {
        ade_ui::demo::stand_here(cx);
        window.refresh();
    });
    settles(set.cx);
    assert!(shown(set.cx).is_empty());
}
