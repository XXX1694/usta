use std::collections::BTreeMap;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::{Shell, ids};
use gpui_kit::base::test_support::snapshots;
use gpui_kit::{Bounds, Context, Entity, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::composer_island;
use crate::support::pointer::bounds;
use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, frame, open, open_session, project, session};

const RESTS: usize = 90;
const A_ROUNDING: f32 = 0.5;

struct Desk<'a> {
    shell: Entity<Shell>,
    sessions: Vec<TaskSession>,
    cx: &'a mut VisualTestContext,
}

type Stand = BTreeMap<String, Bounds<Pixels>>;

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let sessions = vec![
        session(&harbor, "Biometric unlock", AgentStatus::NeedsYou),
        session(&harbor, "Invoice table", AgentStatus::Working),
        session(&harbor, "Uneven splits", AgentStatus::Working),
        session(&harbor, "Rate limit", AgentStatus::ReadyForReview),
    ];
    let mut events = vec![BusEvent::Project(Arc::new(harbor))];
    events.extend(sessions.iter().map(told));
    feed(&shell, cx, events);
    pass(RESTS, cx);
    Desk {
        shell,
        sessions,
        cx,
    }
}

fn told(session: &TaskSession) -> BusEvent {
    BusEvent::Session(Arc::new(session.clone()))
}

fn stand(cx: &mut VisualTestContext) -> Stand {
    let all = cx.update(|window, _| snapshots(window));
    let seen = all.into_iter().filter(|found| found.visible());
    seen.map(|found| (format!("{:?}", found.path()), found.bounds()))
        .collect()
}

fn moved(before: &Stand, after: &Stand) -> Vec<String> {
    let near = |one: Pixels, other: Pixels| (one - other).abs() <= px(A_ROUNDING);
    let same = |one: &Bounds<Pixels>, other: &Bounds<Pixels>| {
        near(one.left(), other.left())
            && near(one.top(), other.top())
            && near(one.right(), other.right())
            && near(one.bottom(), other.bottom())
    };
    let gone = before.keys().filter(|id| !after.contains_key(*id));
    let come = after.keys().filter(|id| !before.contains_key(*id));
    let shifted = before.iter().filter_map(|(id, was)| {
        let is = after.get(id)?;
        (!same(was, is)).then(|| format!("{id}: {was:?} and then {is:?}"))
    });
    gone.map(|id| format!("{id} went later"))
        .chain(come.map(|id| format!("{id} came later")))
        .chain(shifted)
        .collect()
}

impl Desk<'_> {
    fn id(&self, at: usize) -> SessionId {
        self.sessions[at].id
    }

    fn turns(&mut self, at: usize, status: AgentStatus) {
        let mut turned = self.sessions[at].clone();
        turned.agent_status = status;
        turned.touch();
        feed(&self.shell, self.cx, vec![told(&turned)]);
    }

    fn does(&mut self, act: impl FnOnce(&mut Cockpit, &mut Context<Cockpit>)) {
        cockpit(&self.shell, self.cx).update(self.cx, act);
        frame(self.cx);
    }

    fn opens(&mut self, at: usize) {
        let id = self.id(at);
        open_session(&self.shell, self.cx, id);
    }

    fn rests(&mut self) {
        pass(RESTS, self.cx);
    }

    fn shifts_after(&mut self, act: impl FnOnce(&mut Self)) -> Vec<String> {
        self.rests();
        act(self);
        frame(self.cx);
        frame(self.cx);
        let at_once = stand(self.cx);
        self.rests();
        moved(&at_once, &stand(self.cx))
    }
}

fn is_a_motion_and_still_when_reduced(
    cx: &mut TestAppContext,
    begins: fn(&mut Desk<'_>),
    act: fn(&mut Desk<'_>),
) {
    cx.update(|cx| cx.set_reduce_motion(false));
    let mut whole = desk(cx);
    begins(&mut whole);
    let shifts = whole.shifts_after(act);
    assert!(!shifts.is_empty(), "nothing moves here at all");
    let mut calm = desk(cx);
    calm.cx.update(|_, cx| cx.set_reduce_motion(true));
    begins(&mut calm);
    let shifts = calm.shifts_after(act);
    assert!(shifts.is_empty(), "{}", shifts.join("\n"));
}

#[gpui_kit::test]
fn a_session_that_comes_is_at_once_in_the_strip_and_in_its_lane(cx: &mut TestAppContext) {
    is_a_motion_and_still_when_reduced(
        cx,
        |_| {},
        |desk| {
            let mut fresh = desk.sessions[1].clone();
            fresh.id = SessionId::new();
            fresh.title = "Empty state".to_owned();
            feed(&desk.shell, desk.cx, vec![told(&fresh)]);
        },
    );
}

#[gpui_kit::test]
fn a_session_that_goes_leaves_no_room_behind(cx: &mut TestAppContext) {
    is_a_motion_and_still_when_reduced(
        cx,
        |_| {},
        |desk| {
            let gone = BusEvent::SessionDeleted(desk.id(1));
            feed(&desk.shell, desk.cx, vec![gone]);
        },
    );
}

#[gpui_kit::test]
fn a_session_that_asks_is_at_once_first_and_in_the_lane_of_what_waits(cx: &mut TestAppContext) {
    is_a_motion_and_still_when_reduced(cx, |_| {}, |desk| desk.turns(2, AgentStatus::NeedsYou));
}

#[gpui_kit::test]
fn the_first_island_that_waits_gives_its_place_to_the_next_at_once(cx: &mut TestAppContext) {
    is_a_motion_and_still_when_reduced(
        cx,
        |desk| desk.turns(2, AgentStatus::NeedsYou),
        |desk| desk.turns(0, AgentStatus::Working),
    );
}

#[gpui_kit::test]
fn the_plate_lies_at_once_under_the_next_pill(cx: &mut TestAppContext) {
    is_a_motion_and_still_when_reduced(cx, |desk| desk.opens(1), |desk| desk.opens(3));
}

#[gpui_kit::test]
fn the_panel_of_a_chat_opens_and_closes_at_once(cx: &mut TestAppContext) {
    for shown in [true, false] {
        let begins: fn(&mut Desk<'_>) = match shown {
            true => |desk| desk.opens(1),
            false => |desk| {
                desk.opens(1);
                desk.does(|cockpit, cx| cockpit.toggle_panel(cx));
            },
        };
        is_a_motion_and_still_when_reduced(cx, begins, |desk| {
            desk.does(|cockpit, cx| cockpit.toggle_panel(cx));
        });
    }
}

#[gpui_kit::test]
fn a_second_chat_opens_and_closes_beside_the_first_at_once(cx: &mut TestAppContext) {
    fn puts_beside(desk: &mut Desk<'_>) {
        let id = desk.id(2);
        desk.does(move |cockpit, cx| cockpit.open_beside(id, cx));
    }
    fn begins(desk: &mut Desk<'_>) {
        desk.opens(1);
        if bounds(desk.cx, ids::ISLAND_PANEL).is_some() {
            desk.does(|cockpit, cx| cockpit.toggle_panel(cx));
        }
        desk.rests();
    }
    is_a_motion_and_still_when_reduced(cx, begins, puts_beside);
    is_a_motion_and_still_when_reduced(
        cx,
        |desk| {
            begins(desk);
            puts_beside(desk);
        },
        |desk| {
            desk.does(|cockpit, cx| {
                let quiet = cockpit.front_half().other();
                cockpit.close_column(quiet, cx);
            });
        },
    );
}

#[gpui_kit::test]
fn an_answered_question_is_at_once_a_line_of_the_chat(cx: &mut TestAppContext) {
    let mut desk = composer_island::desk(AgentStatus::Working, cx);
    composer_island::cx_reduces_motion(desk.cx);
    let card = composer_island::asks(&mut desk, false);
    pass(RESTS, desk.cx);
    let answer = composer_island::answered(&composer_island::asked_event(&desk.chat, card));
    feed(&desk.shell, desk.cx, vec![answer]);
    frame(desk.cx);
    let at_once = stand(desk.cx);
    pass(RESTS, desk.cx);
    let shifts = moved(&at_once, &stand(desk.cx));
    assert!(shifts.is_empty(), "{}", shifts.join("\n"));
}

#[gpui_kit::test]
fn the_chat_reaches_from_edge_to_panel_while_the_panel_comes_and_goes(cx: &mut TestAppContext) {
    const GAP: f32 = 8.;
    let mut desk = desk(cx);
    desk.opens(1);
    desk.does(|cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    desk.rests();
    let of = |desk: &mut Desk<'_>, id: &'static str| bounds(desk.cx, id);
    let edge = of(&mut desk, ids::ISLAND_CHAT).unwrap().left();
    for _ in 0..2 {
        desk.does(|cockpit, cx| cockpit.toggle_panel(cx));
        for tick in 0..RESTS / 3 {
            for id in [ids::ISLAND_CHAT, ids::ISLAND_FIELD] {
                let island = of(&mut desk, id).unwrap();
                let off = (island.left() - edge).abs();
                assert!(
                    off <= px(1.),
                    "{id} at {tick}: {island:?} begins at {edge:?}"
                );
                if let Some(panel) = of(&mut desk, ids::ISLAND_PANEL) {
                    let gap = panel.left() - island.right();
                    let near = gap >= px(-1.) && gap <= px(GAP + 1.);
                    assert!(near, "{id} at {tick}: {island:?} beside {panel:?}");
                }
            }
            pass(1, desk.cx);
        }
        desk.rests();
    }
}

#[gpui_kit::test]
fn two_chats_share_the_middle_without_bare_glass_while_the_second_comes_and_goes(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(cx);
    desk.opens(1);
    if bounds(desk.cx, ids::ISLAND_PANEL).is_some() {
        desk.does(|cockpit, cx| cockpit.toggle_panel(cx));
    }
    desk.rests();
    let whole = bounds(desk.cx, ids::ISLAND_CHAT).unwrap();
    let second = desk.id(2);
    desk.does(move |cockpit, cx| cockpit.open_beside(second, cx));
    let mut narrower = whole.size.width;
    for tick in 0..RESTS / 3 {
        let front = bounds(desk.cx, ids::ISLAND_CHAT).unwrap();
        let off = (front.left() - whole.left()).abs();
        assert!(off <= px(1.), "{tick}: {front:?} in {whole:?}");
        let width = front.size.width;
        assert!(width <= narrower + px(1.), "{tick}: it only gives way");
        let step = narrower - width;
        assert!(step <= whole.size.width / 4., "{tick}: no jump of {step:?}");
        narrower = width;
        pass(1, desk.cx);
    }
    desk.rests();
    let rests = bounds(desk.cx, ids::ISLAND_CHAT).unwrap().size.width;
    assert!(rests < whole.size.width * 0.6, "{rests:?}");
}
