use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, DiffStat, Project, TaskSession};
use ade_git::Met;
use ade_ui::cockpit::Between;
use ade_ui::{Shell, ids};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    ElementId, Entity, Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext,
    point, px, size,
};

use crate::support::pointer::{goes_down, is_let_go, points_at, stands_pressed};
use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, frame, open, project, session};

const SETTLED: usize = 60;
const MORE_THAN_HOME_SHOWS: usize = 8;
const WITHIN_AN_ISLAND: f32 = 60.;

struct Desk<'a> {
    shell: Entity<Shell>,
    harbor: Project,
    quiet: Project,
    cx: &'a mut VisualTestContext,
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    let (harbor, quiet) = (project("harbor_app"), project("quiet_app"));
    let events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Project(Arc::new(quiet.clone())),
    ];
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    frame(cx);
    Desk {
        shell,
        harbor,
        quiet,
        cx,
    }
}

fn at_work(count: usize, cx: &mut TestAppContext) -> Desk<'_> {
    let mut desk = desk(cx);
    for at in 0..count {
        let busy = session(&desk.harbor, &format!("Task {at}"), AgentStatus::Working);
        desk.hears(busy);
    }
    pass(SETTLED, desk.cx);
    desk
}

impl Desk<'_> {
    fn middle(&mut self, id: impl Into<ElementId>) -> Point<Pixels> {
        let id = id.into();
        self.cx
            .update(|window, _| window.find(id).bounds().center())
    }

    fn shows(&mut self, id: impl Into<ElementId>) -> bool {
        let id = id.into();
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    fn hears(&mut self, session: TaskSession) {
        let told = BusEvent::Session(Arc::new(session));
        feed(&self.shell, self.cx, vec![told]);
    }

    fn answers_and_lets_go(&mut self, line: impl Into<ElementId>) {
        let at = self.middle(line);
        points_at(self.cx, at);
        pass(SETTLED, self.cx);
        assert!(
            !stands_pressed(self.cx, at),
            "a pointer alone presses nothing"
        );
        goes_down(self.cx, at);
        assert!(stands_pressed(self.cx, at), "it answers the press");
        is_let_go(self.cx, at);
        assert!(!stands_pressed(self.cx, at), "let go on the line itself");
        pass(SETTLED, self.cx);
        assert!(!stands_pressed(self.cx, at), "and a second later");
    }

    fn unfolds_the_projects(&mut self) {
        let line = self.middle(ids::HOME_QUIET);
        points_at(self.cx, line);
        goes_down(self.cx, line);
        is_let_go(self.cx, line);
        pass(SETTLED, self.cx);
    }
}

#[gpui_kit::test]
fn the_line_of_the_projects_lets_go_when_the_button_is_let_go_on_it(cx: &mut TestAppContext) {
    let mut desk = at_work(2, cx);
    desk.answers_and_lets_go(ids::HOME_QUIET);
    let quiet = desk.quiet.id;
    assert!(
        desk.shows(ids::home_project(quiet)),
        "the click unfolded them"
    );
}

#[gpui_kit::test]
fn the_line_of_more_sessions_lets_go_too(cx: &mut TestAppContext) {
    let mut desk = at_work(MORE_THAN_HOME_SHOWS, cx);
    desk.answers_and_lets_go(ids::home_more("working"));
}

#[gpui_kit::test]
fn the_line_of_a_collision_lets_go_too(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let mut in_a_copy = |name: &str| {
        let mut busy = session(&desk.harbor, name, AgentStatus::Working);
        busy.project_root = format!("/slots/{name}").into();
        desk.hears(busy.clone());
        busy.project_root
    };
    let roots = [in_a_copy("Pay"), in_a_copy("Profile")];
    let met = Met {
        path: "lib/theme.dart".to_owned(),
        places: 1,
    };
    let between = Between {
        roots,
        files: [met].into_iter().collect(),
    };
    let cockpit = cockpit(&desk.shell, desk.cx);
    cockpit.update(desk.cx, |cockpit, cx| {
        cockpit.show_collisions(vec![between], cx);
    });
    pass(SETTLED, desk.cx);
    let both = cockpit.read_with(desk.cx, |cockpit, _| cockpit.collisions()[0].both);
    desk.answers_and_lets_go(ids::collision(both));
}

#[gpui_kit::test]
fn a_row_that_opens_nothing_does_not_answer_a_press(cx: &mut TestAppContext) {
    let mut desk = at_work(2, cx);
    desk.unfolds_the_projects();
    let row = desk.middle(ids::home_project(desk.quiet.id));
    let beside = row - point(px(WITHIN_AN_ISLAND), px(0.));
    points_at(desk.cx, beside);
    pass(SETTLED, desk.cx);
    goes_down(desk.cx, beside);
    assert!(!stands_pressed(desk.cx, beside), "nothing would follow");
    is_let_go(desk.cx, beside);
    desk.cx
        .update(|window, cx| assert!(!window.has_active_dialog(cx)));
}

#[gpui_kit::test]
fn a_button_inside_a_row_does_not_press_the_row(cx: &mut TestAppContext) {
    let mut desk = at_work(2, cx);
    desk.unfolds_the_projects();
    let quiet = desk.quiet.id;
    let row = desk.middle(ids::home_project(quiet));
    let beside = row - point(px(WITHIN_AN_ISLAND), px(0.));
    let begin = desk.middle(ids::home_begin(quiet));
    points_at(desk.cx, begin);
    pass(SETTLED, desk.cx);
    goes_down(desk.cx, begin);
    assert!(
        !stands_pressed(desk.cx, beside),
        "the button was pressed, not the row"
    );
    is_let_go(desk.cx, begin);
}

#[gpui_kit::test]
fn the_way_of_a_ready_session_does_not_press_its_row(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let mut ready = session(
        &desk.harbor,
        "Biometric unlock",
        AgentStatus::ReadyForReview,
    );
    ready.diff = DiffStat {
        added: 12,
        removed: 3,
        files: 1,
    };
    let id = ready.id;
    desk.hears(ready);
    pass(SETTLED, desk.cx);
    let row = desk.middle(ids::home_card(id));
    let beside = row - point(px(WITHIN_AN_ISLAND), px(0.));
    points_at(desk.cx, beside);
    goes_down(desk.cx, beside);
    assert!(stands_pressed(desk.cx, beside), "the row itself answers");
    let away = beside + point(px(0.), px(300.));
    desk.cx
        .simulate_mouse_move(away, MouseButton::Left, Modifiers::default());
    is_let_go(desk.cx, away);
    assert!(!stands_pressed(desk.cx, beside));

    let review = desk.middle(ids::home_review(id));
    points_at(desk.cx, review);
    pass(SETTLED, desk.cx);
    goes_down(desk.cx, review);
    assert!(
        !stands_pressed(desk.cx, beside),
        "Review was pressed, not the row"
    );
    is_let_go(desk.cx, review);
}

#[gpui_kit::test]
fn a_row_that_changes_its_place_while_pressed_does_not_stay_pressed(cx: &mut TestAppContext) {
    let mut desk = at_work(2, cx);
    let mut busy = session(&desk.harbor, "Biometric unlock", AgentStatus::Working);
    let id = busy.id;
    desk.hears(busy.clone());
    pass(SETTLED, desk.cx);
    let was = desk.middle(ids::home_card(id)) - point(px(WITHIN_AN_ISLAND), px(0.));
    points_at(desk.cx, was);
    goes_down(desk.cx, was);
    assert!(stands_pressed(desk.cx, was));
    busy.agent_status = AgentStatus::NeedsYou;
    busy.attention = Some("Allow Bash: pnpm test".to_owned());
    busy.touch();
    desk.hears(busy);
    pass(SETTLED, desk.cx);
    is_let_go(desk.cx, was);
    pass(SETTLED, desk.cx);
    assert!(!stands_pressed(desk.cx, was), "where it was");
    if desk.shows(ids::home_card(id)) {
        let now = desk.middle(ids::home_card(id)) - point(px(WITHIN_AN_ISLAND), px(0.));
        assert!(!stands_pressed(desk.cx, now), "where it is now");
    }
}
