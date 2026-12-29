use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::cockpit::{CenterView, PanelTab};
use ade_ui::look::ActiveLook as _;
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    Bounds, ElementId, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, point, px,
    size,
};

use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::{bounds, ground_on_top};
use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, open, project, session};

const SETTLED: usize = 90;
const EDGE: f32 = 8.;
const GAP: f32 = 8.;
const GAP_TIGHT: f32 = 4.;
const COLUMN_LEAST: f32 = 264.;
const NEEDS: &str = "needs-you";
const WORKING: &str = "working";
const READY: &str = "review";
const TABS_TO_HOME: usize = 20;

struct Desk<'a> {
    shell: Entity<Shell>,
    asks: SessionId,
    waits: SessionId,
    works: SessionId,
    ready: SessionId,
    cx: &'a mut VisualTestContext,
}

fn told(session: &TaskSession) -> BusEvent {
    BusEvent::Session(Arc::new(session.clone()))
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let asks = session(&harbor, "Biometric unlock", AgentStatus::NeedsYou);
    let waits = session(&harbor, "Invoice table", AgentStatus::NeedsYou);
    let works = session(&harbor, "Uneven splits", AgentStatus::Working);
    let ready = session(&harbor, "Rate limit", AgentStatus::ReadyForReview);
    let all = [&asks, &waits, &works, &ready].map(told);
    let events = [BusEvent::Project(Arc::new(harbor))].into_iter().chain(all);
    feed(&shell, cx, events.collect());
    pass(SETTLED, cx);
    Desk {
        shell,
        asks: asks.id,
        waits: waits.id,
        works: works.id,
        ready: ready.id,
        cx,
    }
}

impl Desk<'_> {
    fn of(&mut self, id: impl Into<ElementId>) -> Bounds<Pixels> {
        let id = id.into();
        bounds(self.cx, id.clone()).unwrap_or_else(|| panic!("{id:?} is not in the window"))
    }

    fn sees(&mut self, id: impl Into<ElementId>) -> bool {
        bounds(self.cx, id.into()).is_some()
    }

    fn lane(&mut self, name: &'static str) -> Bounds<Pixels> {
        self.of(ids::home_lane(name))
    }

    fn with_the_commits_beside(&mut self) {
        let cockpit = cockpit(&self.shell, self.cx);
        cockpit.update(self.cx, |cockpit, cx| {
            cockpit.show_panel(PanelTab::Commits, cx);
        });
        pass(SETTLED, self.cx);
    }

    fn wide(&mut self, width: f32, height: f32) {
        self.cx.simulate_resize(size(px(width), px(height)));
        pass(SETTLED, self.cx);
    }

    fn lanes(&mut self) -> [Bounds<Pixels>; 3] {
        [NEEDS, WORKING, READY].map(|name| self.lane(name))
    }

    fn toggles_the_panel(&mut self) {
        let cockpit = cockpit(&self.shell, self.cx);
        cockpit.update(self.cx, |cockpit, cx| cockpit.toggle_panel(cx));
        pass(SETTLED, self.cx);
    }
}

#[gpui_kit::test]
fn every_session_is_an_island_of_its_own_in_the_lane_of_its_state(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let [needs, working, ready] = desk.lanes();
    let within = |island: Bounds<Pixels>, lane: Bounds<Pixels>| {
        island.left() >= lane.left() && island.right() <= lane.right()
    };
    let (asks, waits) = (desk.asks, desk.waits);
    let asked = desk.of(ids::lit_on_home(asks));
    let waiting = desk.of(ids::home_card(waits));
    let at_work = desk.of(ids::home_card(desk.works));
    let done = desk.of(ids::home_card(desk.ready));
    assert!(within(asked, needs) && within(waiting, needs), "what waits");
    assert!(within(at_work, working), "what works");
    assert!(within(done, ready), "what is ready");
    assert_eq!(waiting.size.width, needs.size.width, "as wide as its lane");
    assert_eq!(at_work.size.width, working.size.width);
    assert!(
        waiting.top() - asked.bottom() >= px(GAP),
        "islands of a lane keep a gap: {asked:?} {waiting:?}"
    );
    let heads = [NEEDS, WORKING, READY].map(|name| desk.of(ids::home_section(name)));
    assert_eq!(
        heads[0].top(),
        heads[1].top(),
        "the capsules stand in a row"
    );
    assert_eq!(heads[1].top(), heads[2].top());
    assert!(heads[1].bottom() <= at_work.top());
}

#[gpui_kit::test]
fn a_wide_window_lays_three_lanes_and_the_overview_as_drawn(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let [needs, working, ready] = desk.lanes();
    let overview = desk.of(ids::HOME_OVERVIEW);
    assert_eq!(needs.left(), px(EDGE));
    assert_eq!(working.left() - needs.right(), px(GAP));
    assert_eq!(ready.left() - working.right(), px(GAP));
    assert_eq!(overview.size.width, px(400.));
    assert_eq!(overview.right(), px(1440. - EDGE));
    assert!(overview.left() - ready.right() >= px(GAP));
    let widths = [needs, working, ready].map(|lane| lane.size.width);
    assert!(widths[0] > widths[1] && widths[1] > widths[2], "{widths:?}");
    assert!((widths[0] - px(372.)).abs() < px(2.), "{widths:?}");
    assert!(
        desk.sees(ids::HOME_HEADLINE),
        "the sentence is in the overview"
    );
    let sentence = desk.of(ids::HOME_HEADLINE);
    assert!(sentence.left() >= overview.left() && sentence.right() <= overview.right());
    assert!(!desk.sees(ids::HOME_TOP));
}

#[gpui_kit::test]
fn a_narrower_window_narrows_the_overview_then_lets_it_go(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.wide(1184., 800.);
    let overview = desk.of(ids::HOME_OVERVIEW);
    assert_eq!(overview.size.width, px(320.));
    for lane in desk.lanes() {
        assert!(lane.size.width >= px(COLUMN_LEAST), "{lane:?}");
    }
    desk.wide(1000., 800.);
    assert!(!desk.sees(ids::HOME_OVERVIEW), "the overview leaves");
    let [needs, working, ready] = desk.lanes();
    assert_eq!(needs.top(), working.top());
    assert_eq!(working.top(), ready.top(), "three lanes side by side");
    let edge = px(1000. - EDGE);
    assert!(
        ready.right() <= edge && ready.right() > edge - px(3.),
        "{ready:?}"
    );
    let top = desk.of(ids::HOME_TOP);
    let sentence = desk.of(ids::HOME_HEADLINE);
    assert!(
        top.bottom() <= needs.top(),
        "the sentence stands above the lanes"
    );
    assert!(sentence.top() >= top.top() && sentence.bottom() <= top.bottom());
}

#[gpui_kit::test]
fn the_narrowest_window_has_two_lanes_and_ready_goes_under_working(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.wide(880., 640.);
    let [needs, working, ready] = desk.lanes();
    assert_eq!(needs.left(), px(EDGE));
    assert_eq!(working.left() - needs.right(), px(GAP_TIGHT));
    assert_eq!(working.left(), ready.left(), "one under the other");
    assert!(ready.top() >= working.bottom());
    assert!(working.right() <= px(880. - EDGE));
    assert!(needs.size.width >= px(COLUMN_LEAST));
}

#[gpui_kit::test]
fn beside_the_right_island_the_same_rule_holds_for_the_room_that_is_left(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.with_the_commits_beside();
    let centre = desk.of(ids::ISLAND_CENTRE);
    let panel = desk.of(ids::ISLAND_PANEL);
    assert_eq!(panel.right(), px(1440. - EDGE));
    assert_eq!(panel.left() - centre.right(), px(GAP));
    assert!(
        !desk.sees(ids::HOME_OVERVIEW),
        "944 are left to Home: the overview has no room"
    );
    let [needs, working, ready] = desk.lanes();
    assert_eq!(needs.left(), centre.left());
    assert_eq!(working.left(), ready.left(), "two lanes: 944 is under 984");
    assert!(working.right() <= centre.right());
    for lane in [needs, working, ready] {
        assert!(lane.size.width >= px(COLUMN_LEAST), "{lane:?}");
    }
    desk.toggles_the_panel();
    assert!(!desk.sees(ids::ISLAND_PANEL), "cmd-j puts the island away");
    assert_eq!(
        desk.of(ids::HOME_OVERVIEW).size.width,
        px(400.),
        "and Home has its whole room again"
    );
}

#[gpui_kit::test]
fn the_overview_is_the_panel_of_home_and_comes_over_the_lanes_where_it_has_no_room(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(cx);
    let beside = desk.lanes();
    desk.toggles_the_panel();
    assert!(
        !desk.sees(ids::HOME_OVERVIEW),
        "the panel of Home is put away"
    );
    let alone = desk.lanes();
    assert!(
        alone[2].right() > beside[2].right(),
        "the lanes take its room"
    );
    assert!(alone[2].right() > px(1440. - EDGE - 3.), "{alone:?}");
    assert!(
        desk.sees(ids::HOME_TOP),
        "the sentence stands above the lanes"
    );
    desk.toggles_the_panel();
    assert_eq!(desk.of(ids::HOME_OVERVIEW).size.width, px(400.));
    assert_eq!(desk.lanes(), beside, "as it was");

    desk.wide(1000., 800.);
    assert!(!desk.sees(ids::HOME_OVERVIEW));
    let lanes = desk.lanes();
    desk.toggles_the_panel();
    let over = desk.of(ids::HOME_OVERVIEW);
    assert_eq!(over.size.width, px(320.));
    assert_eq!(over.right(), px(1000. - EDGE));
    assert_eq!(desk.lanes(), lanes, "the lanes stay where they are");
    assert!(over.left() < lanes[2].right(), "it lies over them");
    let inside = point(over.left() + px(4.), over.bottom() - px(4.));
    let sheet = desk.cx.update(|_, cx| cx.look().glass.overlay);
    assert_eq!(sheet.a, 1.0, "what covers islands is not glass");
    assert_eq!(ground_on_top(desk.cx, inside), Some(sheet.into()));
    assert!(desk.sees(ids::HOME_HEADLINE), "the sentence is said once");
    let beneath = desk.of(ids::home_card(desk.ready)).center();
    assert!(
        over.contains(&beneath),
        "an island lies under it: {beneath:?}"
    );
    desk.cx.simulate_click(beneath, Modifiers::none());
    pass(SETTLED, desk.cx);
    let view = cockpit(&desk.shell, desk.cx).read_with(desk.cx, |cockpit, _| cockpit.view());
    assert_eq!(
        view,
        CenterView::Home,
        "a click on it does not reach the island"
    );
    press(desk.cx, "escape");
    pass(SETTLED, desk.cx);
    assert!(!desk.sees(ids::HOME_OVERVIEW), "escape sends it back");
    desk.toggles_the_panel();
    assert!(desk.sees(ids::HOME_OVERVIEW), "the key calls it again");
    desk.toggles_the_panel();
    assert!(!desk.sees(ids::HOME_OVERVIEW), "and sends it back too");
    desk.wide(1440., 900.);
    assert!(desk.sees(ids::HOME_OVERVIEW), "a wide window has it again");
}

#[gpui_kit::test]
fn the_keyboard_comes_to_what_waits_first_and_goes_from_lane_to_lane(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    bind(&desk.shell, desk.cx);
    let on = |desk: &mut Desk<'_>| {
        let all = [desk.asks, desk.waits, desk.works, desk.ready];
        let row = |id: SessionId| ids::session_menu("home", id);
        all.into_iter().find(|id| has_focus(desk.cx, row(*id)))
    };
    for _ in 0..TABS_TO_HOME {
        if on(&mut desk).is_some() {
            break;
        }
        press(desk.cx, "tab");
    }
    assert_eq!(
        on(&mut desk),
        Some(desk.asks),
        "what waits longest is first"
    );
    press(desk.cx, "down");
    assert_eq!(on(&mut desk), Some(desk.waits), "down stays in the lane");
    press(desk.cx, "right");
    assert_eq!(
        on(&mut desk),
        Some(desk.works),
        "right goes to the next lane"
    );
    press(desk.cx, "right");
    assert_eq!(on(&mut desk), Some(desk.ready));
    press(desk.cx, "right");
    assert_eq!(on(&mut desk), Some(desk.ready), "the last lane holds it");
    press(desk.cx, "left");
    press(desk.cx, "left");
    assert_eq!(
        on(&mut desk),
        Some(desk.asks),
        "left comes back to the first"
    );
    let ring = desk.of(ids::session_menu("home", desk.asks));
    let island = desk.of(ids::lit_on_home(desk.asks));
    assert!(
        ring.size.width > px(0.) && ring.top() >= island.top(),
        "{ring:?}"
    );
}

#[gpui_kit::test]
fn a_click_on_an_island_that_waits_opens_its_question_in_place_of_the_first(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(cx);
    let (asks, waits) = (desk.asks, desk.waits);
    let first = desk.of(ids::lit_on_home(asks)).top();
    assert!(desk.of(ids::lit_on_home(waits)).top() > first);
    assert!(
        !desk.sees(ids::home_card(asks)),
        "the open one is no folded island"
    );
    desk.cx
        .update(|window, cx| window.click(ids::home_card(waits), cx));
    pass(SETTLED, desk.cx);
    let opened = desk.of(ids::lit_on_home(waits)).top();
    assert_eq!(opened, first, "it stands open at the top of its lane");
    assert!(desk.of(ids::lit_on_home(asks)).top() > first);
    assert!(
        desk.sees(ids::home_card(asks)),
        "the first one waits under it"
    );
}
