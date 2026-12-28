use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, DiffStat, TaskSession};
use ade_ui::{Shell, ids, prefs};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, frame, open, project, session};

const SETTLED: usize = 60;
const READY: &str = "1 step left";
const UNTIL_IT_IS_PROVEN_OR_NOT: usize = 240;
const A_TURN_OF_THE_SIGN: std::ops::RangeInclusive<usize> = 12..=15;

struct Desk<'a> {
    shell: Entity<Shell>,
    busy: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn desk(status: AgentStatus, cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let busy = session(&harbor, "Biometric unlock", status);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(busy.clone())),
    ];
    feed(&shell, cx, events);
    pass(SETTLED, cx);
    Desk { shell, busy, cx }
}

impl Desk<'_> {
    fn ends_its_turn(&mut self) {
        self.busy.agent_status = AgentStatus::ReadyForReview;
        self.busy.diff = DiffStat {
            added: 12,
            removed: 3,
            files: 1,
        };
        self.busy.touch();
        let told = BusEvent::Session(Arc::new(self.busy.clone()));
        feed(&self.shell, self.cx, vec![told]);
    }

    fn ticks_on_their_way(&mut self) -> usize {
        self.cx
            .update(|window, _| window.find_all(ids::SIGN_COMES).len())
    }

    fn frames_with_a_tick_coming(&mut self) -> usize {
        self.ticks_seen_coming().0
    }

    fn ticks_seen_coming(&mut self) -> (usize, usize) {
        let (mut frames, mut most) = (0, 0);
        for _ in 0..UNTIL_IT_IS_PROVEN_OR_NOT {
            let coming = self.ticks_on_their_way();
            frames += usize::from(coming > 0);
            most = most.max(coming);
            pass(1, self.cx);
        }
        (frames, most)
    }

    fn says_it_is_ready(&mut self) -> bool {
        let row = ids::session_words("home", self.busy.id);
        self.cx.update(|window, _| {
            let drawn = texts(window);
            let mut own = drawn.iter().filter(|text| text.path().contains(&row));
            own.any(|text| text.text() == READY)
        })
    }
}

#[gpui_kit::test]
fn the_tick_of_a_turn_that_ended_comes_and_then_stands(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, cx);
    assert_eq!(desk.ticks_on_their_way(), 0);
    desk.ends_its_turn();
    let (came, places) = desk.ticks_seen_coming();
    assert!(A_TURN_OF_THE_SIGN.contains(&came), "{came} frames");
    assert_eq!(places, 2, "in the list and on Home");
    assert_eq!(desk.ticks_on_their_way(), 0, "it stands");
    assert!(desk.says_it_is_ready());
    assert_eq!(pass(SETTLED, desk.cx), 0, "and nothing moves any more");
}

#[gpui_kit::test]
fn a_turn_that_ended_out_of_sight_brings_no_tick_later(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, cx);
    let cockpit = cockpit(&desk.shell, desk.cx);
    cockpit.update(desk.cx, |cockpit, cx| {
        cockpit.show_settings(cx);
        if cockpit.sidebar_shown() {
            cockpit.toggle_sidebar(cx);
        }
    });
    pass(SETTLED, desk.cx);
    desk.ends_its_turn();
    assert_eq!(desk.frames_with_a_tick_coming(), 0, "nobody looks");
    cockpit.update(desk.cx, |cockpit, cx| {
        cockpit.show_home(cx);
        cockpit.show_sidebar(cx);
    });
    assert_eq!(desk.frames_with_a_tick_coming(), 0, "it ended long ago");
    assert!(
        desk.says_it_is_ready(),
        "the tick and the words simply stand"
    );
}

#[gpui_kit::test]
fn a_session_found_ready_shows_its_tick_at_once(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::ReadyForReview, cx);
    assert_eq!(desk.frames_with_a_tick_coming(), 0);
}

#[gpui_kit::test]
fn with_reduced_motion_the_tick_is_simply_there(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, cx);
    desk.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    frame(desk.cx);
    desk.ends_its_turn();
    assert_eq!(desk.frames_with_a_tick_coming(), 0);
    assert!(
        desk.says_it_is_ready(),
        "the sign and the words changed all the same"
    );
}
