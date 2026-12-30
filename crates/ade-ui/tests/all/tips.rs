use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, EventBus, Prefs, SessionId, TaskSession, TraceKind, TracePayload,
};
use ade_ui::cockpit::Cockpit;
use ade_ui::prefs::{self, Loaded, SAVE_DELAY};
use ade_ui::tips::{self, Tip};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::agent::permission;
use crate::support::keys::{bind, press};
use crate::support::wakeups::let_cards_rest;
use crate::support::{feed, frame, open, open_session, project, session, trace};

const GONE: Duration = Duration::from_millis(900);

struct Set<'a> {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    asking: TaskSession,
    other: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn set(cx: &mut TestAppContext) -> Set<'_> {
    let set = at_home(cx);
    opens(&set.shell, set.asking.id, set.cx);
    permission(&set.shell, set.asking.id, set.cx);
    settles(set.cx);
    set
}

fn at_home(cx: &mut TestAppContext) -> Set<'_> {
    let (shell, cx) = open(cx, Some(EventBus::new(256)));
    cx.simulate_resize(size(px(1440.), px(900.)));
    let cockpit = bind(&shell, cx);
    cx.update(|_, cx| tips::begin(cx));
    let harbor = project("harbor_app");
    let asking = session(&harbor, "Asks to run", AgentStatus::NeedsYou);
    let other = session(&harbor, "Asks too", AgentStatus::NeedsYou);
    let mut events = vec![BusEvent::Project(Arc::new(harbor))];
    events.extend([&asking, &other].map(|it| BusEvent::Session(Arc::new(it.clone()))));
    feed(&shell, cx, events);
    settles(cx);
    Set {
        shell,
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

fn goes_home(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) {
    cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
    settles(cx);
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
    let set = at_home(cx);
    assert_eq!(
        shown(set.cx),
        ["next-needs-you"],
        "Home says once in words what the capsule of the strip says in keys"
    );
    let (tip, lane, centre) = set.cx.update(|window, _| {
        let tip = window.find(ids::HOME_TIP).bounds();
        let lane = window.find(ids::home_lane("needs-you")).bounds();
        (tip, lane, window.find(ids::ISLAND_CENTRE).bounds())
    });
    assert!(tip.top() >= lane.top(), "at the foot of Home: {tip:?}");
    assert!(tip.bottom() <= centre.bottom() && tip.left() >= centre.left());

    press(set.cx, "cmd-shift-a");
    settles(set.cx);
    let now = set
        .cockpit
        .read_with(set.cx, |cockpit, _| cockpit.shown_session());
    assert_eq!(now, Some(set.asking.id), "who asked first comes first");
    assert!(shown(set.cx).is_empty(), "the deed itself puts it out");
    permission(&set.shell, set.asking.id, set.cx);
    settles(set.cx);
    assert_eq!(shown(set.cx), ["answer"], "the next one, alone");
    click(ids::tip_close("answer"), set.cx);
    for id in [set.other.id, set.asking.id] {
        set.cockpit
            .update(set.cx, |cockpit, cx| cockpit.open_session(id, cx));
        settles(set.cx);
        assert!(shown(set.cx).is_empty(), "and neither comes back");
    }
    goes_home(&set.cockpit, set.cx);
    assert!(shown(set.cx).is_empty(), "on Home neither");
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
    goes_home(&set.cockpit, set.cx);
    assert_eq!(shown(set.cx), ["next-needs-you"]);
}

#[gpui_kit::test]
fn who_closes_two_in_a_row_sees_no_more_until_asking(cx: &mut TestAppContext) {
    let set = at_home(cx);
    click(ids::tip_close("next-needs-you"), set.cx);
    opens(&set.shell, set.asking.id, set.cx);
    permission(&set.shell, set.asking.id, set.cx);
    settles(set.cx);
    click(ids::tip_close("answer"), set.cx);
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
fn a_demo_shows_no_hints(cx: &mut TestAppContext) {
    let set = set(cx);
    set.cx.update(|window, cx| {
        ade_ui::demo::stand_here(cx);
        window.refresh();
    });
    settles(set.cx);
    assert!(shown(set.cx).is_empty());
}

#[gpui_kit::test]
fn a_window_that_did_not_ask_for_hints_has_none(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let asking = session(&harbor, "Asks to run", AgentStatus::NeedsYou);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(asking.clone())),
    ];
    feed(&shell, cx, events);
    opens(&shell, asking.id, cx);
    permission(&shell, asking.id, cx);
    settles(cx);
    assert!(shown(cx).is_empty());
}

#[gpui_kit::test]
fn a_plan_neither_shows_nor_spends_the_hint_about_a_request(cx: &mut TestAppContext) {
    let set = set(cx);
    set.cx.update(|_, cx| {
        prefs::change(cx, |prefs| prefs.hints.did("next-needs-you"));
    });
    let plan = trace(&set.asking, TraceKind::Permission, "Plan ready for review").with_payload(
        TracePayload::Permission {
            request_id: "permission-2".to_owned(),
            tool: "ExitPlanMode".to_owned(),
            detail: "Add unlock".to_owned(),
            asked: None,
            decision: None,
            settled: None,
        },
    );
    let other = set.other.id;
    let mut plan = plan;
    plan.session_id = other;
    let card = plan.id;
    feed(&set.shell, set.cx, vec![BusEvent::Trace(Arc::new(plan))]);
    opens(&set.shell, other, set.cx);
    assert!(shown(set.cx).is_empty(), "a plan explains itself");
    let_cards_rest(set.cx);
    click(ids::permission_action(card, "allow"), set.cx);
    opens(&set.shell, set.asking.id, set.cx);
    assert_eq!(shown(set.cx), ["answer"], "it is still to come");
}
