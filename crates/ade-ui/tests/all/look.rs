use std::sync::Arc;

use crate::support::kept::call_the_projects;
use crate::support::keys::bind;
use crate::support::mac::{Mac, SIGNED_IN, until};
use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, frame, open, open_session, project, session, trace};
use ade_core::{
    AgentStatus, BusEvent, DiffStat, PlanUsage, Project, TaskSession, TraceKind, TracePayload,
};
use ade_ui::cockpit::{CenterView, GroupKey};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    ElementId, Entity, Modifiers, MouseButton, Pixels, TestAppContext, VisualTestContext, point,
    px, size,
};

const HEAD: f32 = 52.;
const ISLAND_HEAD: f32 = 52.;
const LONG: &str = "Rewrite the onboarding flow so that a person who never saw the product understands the pricing page";

struct Crowd {
    asking: TaskSession,
    ready: TaskSession,
    idle: TaskSession,
    project: Project,
}

fn crowd(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Crowd {
    let project = project("paradev-marketing-site-and-documentation-portal");
    let mut asking = session(&project, LONG, AgentStatus::NeedsYou);
    asking.attention = Some("Allow Bash: pnpm --filter @paradev/site exec playwright".to_owned());
    asking.diff = DiffStat {
        added: 12_400,
        removed: 3_870,
        files: 14,
    };
    asking.plan = Some(PlanUsage {
        five_hour_percent: Some(92),
        weekly_percent: Some(64),
        ..PlanUsage::default()
    });
    let ready = session(&project, LONG, AgentStatus::ReadyForReview);
    let idle = session(&project, LONG, AgentStatus::Idle);
    let mut events = vec![BusEvent::Project(Arc::new(project.clone()))];
    events.extend(
        [&asking, &ready, &idle].map(|session| BusEvent::Session(Arc::new(session.clone()))),
    );
    let edit = trace(&ready, TraceKind::FileEdit, "Edit").with_payload(TracePayload::FileEdit {
        path: "lib/total.dart".to_owned(),
        diff: String::new(),
        added: 12,
        removed: 3,
    });
    events.push(BusEvent::Trace(Arc::new(edit.finished())));
    feed(shell, cx, events);
    Crowd {
        asking,
        ready,
        idle,
        project,
    }
}

fn resize(cx: &mut VisualTestContext, width: f32, height: f32) {
    cx.simulate_resize(size(px(width), px(height)));
    frame(cx);
    frame(cx);
}

fn span(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> (Pixels, Pixels) {
    let id = id.into();
    cx.update(|window, _| {
        let bounds = window.find(id).bounds();
        (bounds.left(), bounds.right())
    })
}

fn shows(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

#[gpui_kit::test]
fn one_strip_stands_at_the_top_and_the_heads_of_the_islands_share_a_line_under_it(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    resize(cx, 1440., 900.);
    let crowd = crowd(&shell, cx);
    open_session(&shell, cx, crowd.asking.id);
    cx.update(|window, _| {
        let strip = window.find(ids::WINDOW_STRIP).bounds();
        assert_eq!((strip.top(), strip.size.height), (px(0.), px(HEAD)));
        assert_eq!(strip.size.width, px(1440.));
        assert!(window.try_find(ids::SIDEBAR_GROUPS).is_none());
        for head in [ids::SESSION_HEAD, ids::PANEL_HEAD] {
            let bounds = window.find(head).bounds();
            assert_eq!(bounds.top(), px(HEAD), "{head}");
            assert_eq!(bounds.size.height, px(ISLAND_HEAD), "{head}");
        }
        let lights = match window.is_fullscreen() {
            true => px(12.),
            #[cfg(target_os = "macos")]
            false => px(86.),
            #[cfg(not(target_os = "macos"))]
            false => px(12.),
        };
        let first = window.find(ids::STRIP_HOME).bounds();
        assert!(
            first.left() >= lights,
            "the lights keep their room: {first:?}"
        );
        for door in [ids::STRIP_HOME, ids::STRIP_PROJECTS, ids::STRIP_SEARCH] {
            let door = window.find(door).bounds();
            assert!(
                door.top() >= px(0.) && door.bottom() <= px(HEAD),
                "{door:?}"
            );
            let middle = door.center().y;
            assert!((middle - px(HEAD / 2.)).abs() <= px(1.), "{door:?}");
        }
    });
}

fn drag_from(head: &'static str, inset: f32, cx: &mut VisualTestContext) {
    let bounds = cx.update(|window, _| window.find(head).bounds());
    let at = point(bounds.right() - px(inset), bounds.top() + px(4.));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        point(at.x + px(6.), at.y),
        Some(MouseButton::Left),
        Modifiers::none(),
    );
}

#[gpui_kit::test]
#[should_panic(expected = "not implemented")]
fn an_empty_part_of_the_strip_moves_the_window(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    resize(cx, 1440., 900.);
    crowd(&shell, cx);
    drag_from(ids::STRIP_ROOM, 6., cx);
}

#[gpui_kit::test]
#[should_panic(expected = "not implemented")]
fn an_empty_part_of_the_page_head_moves_the_window(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    resize(cx, 1440., 900.);
    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.open_board(cx));
    frame(cx);
    drag_from(ids::PAGE_HEAD, 200., cx);
}

#[gpui_kit::test]
#[should_panic(expected = "not implemented")]
fn an_empty_part_of_the_panel_head_moves_the_window(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    resize(cx, 1440., 900.);
    let crowd = crowd(&shell, cx);
    open_session(&shell, cx, crowd.asking.id);
    drag_from(ids::PANEL_HEAD, 40., cx);
}

#[gpui_kit::test]
fn a_press_on_a_door_of_the_strip_never_moves_the_window(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    resize(cx, 1440., 900.);
    bind(&shell, cx);
    crowd(&shell, cx);
    let at = cx.update(|window, _| window.find(ids::STRIP_PROJECTS).bounds().center());
    let drift = point(at.x + px(2.), at.y);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(drift, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(drift, MouseButton::Left, Modifiers::none());
    frame(cx);
    let cockpit = cockpit(&shell, cx);
    assert!(
        cockpit.read_with(cx, |cockpit, _| cockpit.projects_open()),
        "the press was a click on the door"
    );
    assert!(shows(cx, ids::PROJECTS_POPOVER));
}

#[gpui_kit::test]
fn the_counter_opens_a_session_that_needs_the_person(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = bind(&shell, cx);
    let crowd = crowd(&shell, cx);
    open_session(&shell, cx, crowd.ready.id);
    cx.update(|window, cx| window.click(ids::TITLE_WAITING, cx));
    frame(cx);
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.shown_session(), Some(crowd.asking.id));
    });
    cx.update(|window, cx| window.click(ids::TITLE_WAITING, cx));
    frame(cx);
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(
            cockpit.shown_session(),
            Some(crowd.ready.id),
            "who asks comes first, the changes to read after that"
        );
    });
}

#[gpui_kit::test]
fn long_names_never_push_the_actions_out_of_a_row(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let crowd = crowd(&shell, cx);
    for (width, height) in [(1440., 900.), (1000., 700.), (880., 640.)] {
        resize(cx, width, height);
        let (_, page) = span(cx, ids::ISLAND_CENTRE);
        let answer = span(cx, ids::home_answer(crowd.asking.id));
        assert!(
            answer.0 < answer.1 && answer.1 < page,
            "Answer fits at {width}"
        );
        cx.update(|window, cx| window.hover(ids::home_card(crowd.ready.id), cx));
        frame(cx);
        let (left, right) = span(cx, ids::home_card(crowd.ready.id));
        let review = span(cx, ids::home_review(crowd.ready.id));
        assert!(right <= page, "the row fits at {width}");
        assert!(left < review.0 && review.1 < page, "Review fits at {width}");
    }
}

#[gpui_kit::test]
fn the_session_head_keeps_its_buttons_in_a_narrow_window(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let crowd = crowd(&shell, cx);
    open_session(&shell, cx, crowd.asking.id);
    for (width, height) in [(1440., 900.), (1000., 700.), (930., 640.)] {
        resize(cx, width, height);
        let (_, head) = span(cx, ids::SESSION_HEAD);
        let (left, right) = span(cx, ids::SESSION_PANEL_TOGGLE);
        assert!(left < right && right <= head, "at {width}");
    }
}

#[gpui_kit::test]
fn a_row_of_the_projects_takes_two_lines_and_a_pill_one(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let crowd = crowd(&shell, cx);
    let ended = session(&crowd.project, "Old task", AgentStatus::Done);
    let events = vec![BusEvent::Session(Arc::new(ended.clone()))];
    feed(&shell, cx, events);
    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.toggle_pin(ended.id, cx));
    call_the_projects(&shell, cx);
    pass(30, cx);
    cx.update(|window, _| {
        let height = |id| window.find(ids::sidebar_session(id)).bounds().size.height;
        assert_eq!(height(crowd.asking.id), px(48.));
        assert_eq!(height(crowd.idle.id), px(48.));
        assert!(window.find(ids::sidebar_waiting(crowd.asking.id)).visible());
        let pills = [crowd.asking.id, crowd.idle.id, ended.id].map(ids::pill);
        let high = pills.map(|pill| window.find(pill).bounds().size.height);
        assert_eq!(
            high,
            [px(26.); 3],
            "a pill is one line, whatever its session says"
        );
        assert!(window.find(ids::STRIP_LIMITS).visible());
    });
}

#[gpui_kit::test]
fn a_quiet_project_opens_its_page_from_the_projects(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let infra = project("infra");
    let crowd = crowd(&shell, cx);
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(infra.clone()))]);
    pass(30, cx);
    let cockpit = cockpit(&shell, cx);
    call_the_projects(&shell, cx);
    cx.update(|window, cx| {
        window.click(ids::sidebar_group(GroupKey::Project(infra.id)), cx);
    });
    frame(cx);
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.view(), CenterView::Project(infra.id));
        assert!(
            !cockpit.projects_open(),
            "its page is open, the projects went"
        );
    });
    call_the_projects(&shell, cx);
    cx.update(|window, cx| {
        window.click(ids::sidebar_group(GroupKey::Project(crowd.project.id)), cx);
    });
    frame(cx);
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(
            cockpit.view(),
            CenterView::Project(infra.id),
            "a project with sessions folds them instead"
        );
    });
}

#[gpui_kit::test]
fn an_empty_store_welcomes_and_offers_the_first_project(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", "2.1.357 (Claude Code)");
    mac.account("bin", SIGNED_IN);
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.check_readiness(cx));
    until(cx, "the look at Claude Code", |cx| {
        cockpit.read_with(cx, |cockpit, _| cockpit.readiness().is_settled())
    });
    assert!(shows(cx, ids::HOME_WELCOME));
    assert!(shows(cx, ids::HOME_START));
    assert!(!shows(cx, ids::HOME_NEW_SESSION));

    let infra = project("infra");
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(infra.clone()))]);
    assert!(!shows(cx, ids::HOME_WELCOME));
    assert!(shows(cx, ids::HOME_NEW_SESSION));
    assert!(!shows(cx, ids::home_begin(infra.id)), "it is asked above");
    for at in 0..3 {
        assert!(shows(cx, ids::first_task(at)), "{at}");
    }
}
