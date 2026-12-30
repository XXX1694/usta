use std::sync::Arc;
use std::time::Duration;

use crate::support::wakeups::{Wakeups, live_for, pass, watch};
use crate::support::{cockpit, feed, frame, open, project, session};
use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::cockpit::Cockpit;
use ade_ui::{Shell, prefs};
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

const SETTLED: usize = 90;
const WATCHED: Duration = Duration::from_secs(2);
const STEPS: usize = 50;
const PLACES: [Place; 4] = [Place::Home, Place::Session, Place::Settings, Place::Project];

#[derive(Clone, Copy, Debug)]
enum Place {
    Home,
    Session,
    Settings,
    Project,
}

struct Desk<'a> {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    first: SessionId,
    cx: &'a mut VisualTestContext,
}

fn desk(status: AgentStatus, agents: usize, cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let rests = session(&harbor, "Currency picker", AgentStatus::Idle);
    let busy: Vec<TaskSession> = (0..agents)
        .map(|at| session(&harbor, &format!("Work {at}"), status))
        .collect();
    let first = busy[0].id;
    let mut events = vec![BusEvent::Project(Arc::new(harbor))];
    let all = busy.into_iter().chain([rests]);
    events.extend(all.map(|session| BusEvent::Session(Arc::new(session))));
    feed(&shell, cx, events);
    let cockpit = cockpit(&shell, cx);
    Desk {
        shell,
        cockpit,
        first,
        cx,
    }
}

impl Desk<'_> {
    fn everywhere(&mut self, mut check: impl FnMut(&str, Wakeups)) {
        for projects in [false, true] {
            for place in PLACES {
                self.go(place, projects);
                let woke = watch(&self.shell, self.cx);
                live_for(WATCHED, self.cx);
                check(&format!("{place:?}, projects {projects}"), woke);
            }
        }
    }

    fn go(&mut self, place: Place, projects: bool) {
        let first = self.first;
        self.cockpit.update(self.cx, |cockpit, cx| {
            let project = cockpit.state().session(first).unwrap().project_id.unwrap();
            match place {
                Place::Home => cockpit.show_home(cx),
                Place::Session => cockpit.open_session(first, cx),
                Place::Settings => cockpit.show_settings(cx),
                Place::Project => cockpit.open_project(project, cx),
            }
        });
        frame(self.cx);
        if projects {
            self.cockpit
                .update(self.cx, |cockpit, cx| cockpit.toggle_projects(cx));
            frame(self.cx);
            live_for(Duration::from_millis(1_500), self.cx);
        }
        pass(SETTLED, self.cx);
    }
}

#[gpui_kit::test]
fn one_working_agent_wakes_one_view_a_step(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, 1, cx);
    desk.everywhere(|place, woke| {
        assert!(woke.count() <= STEPS, "{place}: {} wakeups", woke.count());
        assert_eq!(woke.count(), woke.frames(), "{place}");
    });
}

#[gpui_kit::test]
fn ten_working_agents_draw_no_more_frames_than_one(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, 10, cx);
    desk.everywhere(|place, woke| {
        assert!(woke.frames() <= STEPS, "{place}: {} frames", woke.frames());
        assert!(woke.count() <= STEPS * 2, "{place}: {}", woke.count());
    });
}

#[gpui_kit::test]
fn home_has_no_background_to_wake_when_the_marks_are_left_behind(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, 1, cx);
    desk.go(Place::Session, false);
    live_for(Duration::from_millis(30), desk.cx);
    desk.cockpit
        .update(desk.cx, |cockpit, cx| cockpit.show_home(cx));
    desk.cx.run_until_parked();
    live_for(Duration::from_millis(500), desk.cx);
    let woke = watch(&desk.shell, desk.cx);
    live_for(WATCHED, desk.cx);
    assert_eq!(
        woke.count(),
        0,
        "islands on the glass of the window stand still"
    );
}

#[gpui_kit::test]
fn nobody_at_work_wakes_nothing(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Idle, 3, cx);
    desk.everywhere(|place, woke| assert_eq!(woke.count(), 0, "{place}"));
}

#[gpui_kit::test]
fn with_reduced_motion_nobody_wakes_anything(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, 3, cx);
    desk.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    desk.everywhere(|place, woke| assert_eq!(woke.count(), 0, "{place}"));
}
