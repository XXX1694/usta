use std::sync::Arc;

use crate::support::keys::{bind, has_focus, onto_the_search_row, press};
use crate::support::pointer::bounds;
use crate::support::wakeups::{UNTIL_IT_STANDS, let_the_toolkit_rest, nudge, pass};
use crate::support::{feed, frame, open, open_session, project, session};
use ade_core::{AgentStatus, BusEvent, PlanUsage, SessionId, TaskSession};
use ade_ui::cockpit::{CenterView, Cockpit};
use ade_ui::look::ActiveLook as _;
use ade_ui::{Shell, ids};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Bounds, ElementId, Entity, Pixels, TestAppContext, VisualTestContext, px, size};

pub const HEAD: f32 = 52.;
pub const EDGE: f32 = 8.;
#[cfg(target_os = "macos")]
const LIGHTS: f32 = 86.;
#[cfg(not(target_os = "macos"))]
const LIGHTS: f32 = 12.;
const WITHOUT_LIGHTS: f32 = 12.;

pub fn room_of_the_lights(cx: &mut VisualTestContext) -> Pixels {
    match cx.update(|window, _| window.is_fullscreen()) {
        true => px(WITHOUT_LIGHTS),
        false => px(LIGHTS),
    }
}

pub struct Desk<'a> {
    pub shell: Entity<Shell>,
    pub cockpit: Entity<Cockpit>,
    pub sessions: Vec<TaskSession>,
    pub cx: &'a mut VisualTestContext,
}

pub fn desk(count: usize, cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    let cockpit = bind(&shell, cx);
    let harbor = project("harbor_app");
    let sessions: Vec<TaskSession> = (0..count)
        .map(|at| session(&harbor, &format!("Task {at}"), AgentStatus::Working))
        .collect();
    let mut events = vec![BusEvent::Project(Arc::new(harbor))];
    let known = sessions.iter().cloned();
    events.extend(known.map(|session| BusEvent::Session(Arc::new(session))));
    feed(&shell, cx, events);
    let mut desk = Desk {
        shell,
        cockpit,
        sessions,
        cx,
    };
    desk.wide(1440., 900.);
    desk
}

impl Desk<'_> {
    pub fn wide(&mut self, width: f32, height: f32) {
        self.cx.simulate_resize(size(px(width), px(height)));
        pass(UNTIL_IT_STANDS, self.cx);
    }

    pub fn of(&mut self, id: impl Into<ElementId>) -> Bounds<Pixels> {
        let id = id.into();
        bounds(self.cx, id.clone()).unwrap_or_else(|| panic!("{id:?} is not in the window"))
    }

    pub fn sees(&mut self, id: impl Into<ElementId>) -> bool {
        bounds(self.cx, id.into()).is_some()
    }

    pub fn click(&mut self, id: impl Into<ElementId>) {
        let id = id.into();
        self.cx.update(|window, cx| window.click(id, cx));
        frame(self.cx);
    }

    pub fn listed(&mut self) -> Vec<SessionId> {
        self.cockpit
            .read_with(self.cx, |cockpit, _| cockpit.listed_sessions())
    }

    pub fn shown(&mut self) -> Option<SessionId> {
        self.cockpit
            .read_with(self.cx, |cockpit, _| cockpit.shown_session())
    }

    pub fn view(&mut self) -> CenterView {
        self.cockpit.read_with(self.cx, |cockpit, _| cockpit.view())
    }

    pub fn tells(&mut self, session: &TaskSession, status: AgentStatus) {
        let mut next = session.clone();
        next.agent_status = status;
        next.attention = (status == AgentStatus::NeedsYou).then(|| "Allow Bash: make".to_owned());
        next.touch();
        feed(
            &self.shell,
            self.cx,
            vec![BusEvent::Session(Arc::new(next))],
        );
        pass(UNTIL_IT_STANDS, self.cx);
    }

    pub fn name_of(&mut self, id: impl Into<ElementId>) -> Option<String> {
        let id = id.into();
        self.cx
            .update(|window, _| window.find(id).label().map(str::to_owned))
    }

    pub fn has_a_dialog(&mut self) -> bool {
        self.cx.update(|window, cx| window.has_active_dialog(cx))
    }
}
#[gpui_kit::test]
fn the_doors_of_the_strip_lead_home_to_the_search_and_to_a_new_session(cx: &mut TestAppContext) {
    let mut desk = desk(2, cx);
    let first = desk.sessions[0].id;
    open_session(&desk.shell, desk.cx, first);
    assert_eq!(desk.view(), CenterView::Session);
    let named = [
        (ids::STRIP_HOME, "Home"),
        (ids::STRIP_PROJECTS, "Projects"),
        (ids::STRIP_NEW_SESSION, "New session"),
        (ids::STRIP_SEARCH, "Search"),
        (ids::STRIP_PANEL, "Hide panel"),
    ];
    for (door, name) in named {
        assert_eq!(desk.name_of(door).as_deref(), Some(name), "{door}");
        let place = desk.of(door);
        assert!(
            place.top() >= px(0.) && place.bottom() <= px(HEAD),
            "{door}"
        );
    }
    desk.click(ids::STRIP_HOME);
    assert_eq!(desk.view(), CenterView::Home);
    assert_eq!(
        desk.name_of(ids::STRIP_PANEL).as_deref(),
        Some("Overview"),
        "on Home the panel is the overview"
    );
    desk.click(ids::STRIP_SEARCH);
    assert!(desk.has_a_dialog(), "the search opens the palette");
    press(desk.cx, "escape");
    assert!(!desk.has_a_dialog());
    desk.click(ids::STRIP_NEW_SESSION);
    assert!(desk.has_a_dialog(), "the plus begins a session");
    assert!(desk.sees(ids::NEW_SESSION_FORM));
}

#[gpui_kit::test]
fn the_panel_door_turns_the_panel_of_a_session_and_the_overview_of_home(cx: &mut TestAppContext) {
    let mut desk = desk(2, cx);
    assert!(desk.sees(ids::HOME_OVERVIEW));
    desk.click(ids::STRIP_PANEL);
    assert!(!desk.sees(ids::HOME_OVERVIEW), "put away from the strip");
    desk.click(ids::STRIP_PANEL);
    assert!(desk.sees(ids::HOME_OVERVIEW));
    let first = desk.sessions[0].id;
    open_session(&desk.shell, desk.cx, first);
    desk.cockpit.update(desk.cx, |cockpit, cx| {
        cockpit.show_panel(ade_ui::cockpit::PanelTab::Preview, cx);
    });
    pass(UNTIL_IT_STANDS, desk.cx);
    assert!(desk.sees(ids::ISLAND_PANEL));
    desk.click(ids::STRIP_PANEL);
    pass(UNTIL_IT_STANDS, desk.cx);
    assert!(!desk.sees(ids::ISLAND_PANEL));
    assert_eq!(
        desk.name_of(ids::STRIP_PANEL).as_deref(),
        Some("Show panel")
    );
}

#[gpui_kit::test]
fn who_needs_the_person_is_counted_in_the_strip_and_one_click_goes_there(cx: &mut TestAppContext) {
    let mut desk = desk(3, cx);
    assert!(!desk.sees(ids::TITLE_WAITING), "nobody waits, no capsule");
    let (calm, asks, also) = (
        desk.sessions[0].clone(),
        desk.sessions[1].clone(),
        desk.sessions[2].clone(),
    );
    desk.tells(&asks, AgentStatus::NeedsYou);
    assert_eq!(
        desk.name_of(ids::TITLE_WAITING).as_deref(),
        Some("1 needs you"),
        "on Home too"
    );
    desk.tells(&also, AgentStatus::NeedsYou);
    assert_eq!(
        desk.name_of(ids::TITLE_WAITING).as_deref(),
        Some("2 need you")
    );
    open_session(&desk.shell, desk.cx, calm.id);
    desk.click(ids::TITLE_WAITING);
    let first = desk.shown();
    assert!(
        first == Some(asks.id) || first == Some(also.id),
        "{first:?}"
    );
    press(desk.cx, "cmd-shift-a");
    let second = desk.shown();
    assert!(
        second.is_some() && second != first,
        "the key goes on to the next"
    );
    desk.tells(&asks, AgentStatus::Working);
    desk.tells(&also, AgentStatus::Working);
    assert!(
        !desk.sees(ids::TITLE_WAITING),
        "it leaves with the last one"
    );
}

#[gpui_kit::test]
fn the_strip_gives_way_by_the_width_of_the_window(cx: &mut TestAppContext) {
    let mut desk = desk(3, cx);
    let asks = desk.sessions[1].clone();
    let mut with_a_plan = desk.sessions[0].clone();
    with_a_plan.plan = Some(PlanUsage {
        five_hour_percent: Some(41),
        weekly_percent: Some(18),
        five_hour_resets_at: None,
        weekly_resets_at: None,
    });
    feed(
        &desk.shell,
        desk.cx,
        vec![BusEvent::Session(Arc::new(with_a_plan))],
    );
    desk.tells(&asks, AgentStatus::NeedsYou);
    let in_a_row = |desk: &mut Desk<'_>, width: f32, doors: &[&'static str]| {
        let places: Vec<Bounds<Pixels>> = doors.iter().map(|door| desk.of(*door)).collect();
        for pair in places.windows(2) {
            assert!(pair[0].right() <= pair[1].left(), "at {width}: {pair:?}");
        }
        let last = places.last().unwrap();
        assert!(last.right() <= px(width - EDGE) + px(0.5), "at {width}");
        let lights = room_of_the_lights(desk.cx);
        assert!(places[0].left() >= lights, "at {width}");
    };
    let whole = [
        ids::STRIP_HOME,
        ids::STRIP_PROJECTS,
        ids::STRIP_PILLS,
        ids::TITLE_WAITING,
        ids::STRIP_LIMITS,
        ids::STRIP_SEARCH,
        ids::STRIP_PANEL,
    ];
    in_a_row(&mut desk, 1440., &whole);
    assert_eq!(
        desk.name_of(ids::STRIP_LIMITS).as_deref(),
        Some("5h 41%, week 18%")
    );
    let worded = desk.of(ids::TITLE_WAITING).size.width;
    desk.wide(1184., 800.);
    in_a_row(&mut desk, 1184., &whole);
    desk.wide(1000., 800.);
    in_a_row(&mut desk, 1000., &whole);
    let figure = desk.of(ids::TITLE_WAITING).size.width;
    assert!(figure < worded, "under 1184 the counter is a figure");
    assert_eq!(
        desk.name_of(ids::TITLE_WAITING).as_deref(),
        Some("1 needs you"),
        "its name stays whole for a screen reader"
    );
    desk.wide(880., 640.);
    assert!(!desk.sees(ids::STRIP_LIMITS), "under 1000 the limits leave");
    let narrow = [
        ids::STRIP_HOME,
        ids::STRIP_PROJECTS,
        ids::STRIP_PILLS,
        ids::TITLE_WAITING,
        ids::STRIP_SEARCH,
        ids::STRIP_PANEL,
    ];
    in_a_row(&mut desk, 880., &narrow);
    desk.click(ids::STRIP_HOME);
    desk.wide(1440., 900.);
    desk.click(ids::STRIP_LIMITS);
    assert_eq!(
        desk.view(),
        CenterView::Settings,
        "the limits lead to the usage"
    );
}

#[gpui_kit::test]
fn the_strip_at_rest_asks_for_no_frames_when_motion_is_reduced(cx: &mut TestAppContext) {
    let mut desk = desk(6, cx);
    desk.cx.update(|_, cx| cx.set_reduce_motion(true));
    let asks = desk.sessions[2].clone();
    desk.tells(&asks, AgentStatus::NeedsYou);
    let first = desk.sessions[0].id;
    open_session(&desk.shell, desk.cx, first);
    pass(UNTIL_IT_STANDS, desk.cx);
    let_the_toolkit_rest(desk.cx);
    let strip = desk
        .shell
        .read_with(desk.cx, |shell, _| shell.strip().clone());
    let woken = std::rc::Rc::new(std::cell::Cell::new(0));
    let heard = woken.clone();
    let _watching = desk
        .cx
        .update(|_, cx| cx.observe(&strip, move |_, _| heard.set(heard.get() + 1)));
    let asked: usize = (0..120).map(|_| nudge(desk.cx)).sum();
    assert_eq!(
        woken.get(),
        0,
        "with reduced motion working pills do not redraw the strip"
    );
    assert_eq!(asked, 0, "the strip at rest asks for no frames");
}

#[gpui_kit::test]
fn from_eleven_eighty_four_who_needs_you_shows_its_keys_and_an_amber_dot(cx: &mut TestAppContext) {
    let mut desk = desk(3, cx);
    let (open, asks, also) = (
        desk.sessions[0].clone(),
        desk.sessions[1].clone(),
        desk.sessions[2].clone(),
    );
    desk.tells(&asks, AgentStatus::NeedsYou);
    desk.tells(&also, AgentStatus::NeedsYou);
    open_session(&desk.shell, desk.cx, open.id);
    desk.wide(1184., 800.);
    assert_eq!(
        desk.name_of(ids::TITLE_WAITING).as_deref(),
        Some("2 need you")
    );
    let worded = desk.of(ids::TITLE_WAITING).size.width;
    let waits = desk.cx.update(|_, cx| cx.look().state.waits);
    let waiting = desk.of(ids::TITLE_WAITING);
    let mut found = None;
    for step in 8..(f32::from(waiting.size.width) as i32) {
        let at = gpui_kit::point(waiting.right() - px(step as f32), waiting.center().y);
        if let Some(mark) =
            crate::support::pointer::ground_on_top(desk.cx, at).and_then(|ground| ground.as_solid())
            && (mark.h - waits.h).abs() < 0.05
        {
            found = Some(mark);
            break;
        }
    }
    assert!(found.is_some(), "an amber dot when somebody else waits");
    desk.wide(1000., 800.);
    let figure = desk.of(ids::TITLE_WAITING).size.width;
    assert!(
        figure < worded,
        "under 1184 the words and keys leave: {figure:?} < {worded:?}"
    );
    assert_eq!(
        desk.name_of(ids::TITLE_WAITING).as_deref(),
        Some("2 need you"),
        "its spoken name stays whole"
    );
}

#[gpui_kit::test]
fn a_pill_is_selected_when_open_and_projects_are_expanded_when_listed(cx: &mut TestAppContext) {
    let desk = desk(2, cx);
    let first = desk.sessions[0].id;
    open_session(&desk.shell, desk.cx, first);
    pass(UNTIL_IT_STANDS, desk.cx);
    let selected = desk
        .cx
        .update(|window, _| window.find(ids::pill(first)).selected());
    assert_eq!(selected, Some(true));
    let other = desk.sessions[1].id;
    let other_selected = desk
        .cx
        .update(|window, _| window.find(ids::pill(other)).selected());
    assert_eq!(other_selected, Some(false));
    let closed = desk
        .cx
        .update(|window, _| window.find(ids::STRIP_PROJECTS).expanded());
    assert_eq!(closed, Some(false));
    press(desk.cx, "cmd-b");
    pass(UNTIL_IT_STANDS, desk.cx);
    let open = desk
        .cx
        .update(|window, _| window.find(ids::STRIP_PROJECTS).expanded());
    assert_eq!(open, Some(true));
}

#[gpui_kit::test]
fn a_focused_pill_keeps_the_keyboard_and_is_a_button(cx: &mut TestAppContext) {
    let desk = desk(2, cx);
    let first = desk.sessions[0].id;
    open_session(&desk.shell, desk.cx, first);
    onto_the_search_row(desk.cx);
    press(desk.cx, "shift-tab");
    press(desk.cx, "shift-tab");
    assert!(has_focus(desk.cx, ids::pill(first)));
    let role = desk
        .cx
        .update(|window, _| window.find(ids::pill(first)).role());
    assert_eq!(
        role,
        Some(gpui_kit::Role::Button),
        "a pill takes the keyboard ring of a button"
    );
}

#[gpui_kit::test]
fn a_waiting_pill_is_marked_for_full_ink(cx: &mut TestAppContext) {
    let mut desk = desk(3, cx);
    let (open, asks, calm) = (
        desk.sessions[0].clone(),
        desk.sessions[1].clone(),
        desk.sessions[2].clone(),
    );
    desk.tells(&asks, AgentStatus::NeedsYou);
    open_session(&desk.shell, desk.cx, open.id);
    pass(UNTIL_IT_STANDS, desk.cx);
    assert!(
        desk.sees(ids::pill_waits(asks.id)),
        "a waiting pill is marked, so it takes full ink"
    );
    assert!(
        !desk.sees(ids::pill_waits(calm.id)),
        "a calm pill stays quiet"
    );
    assert_ne!(desk.shown(), Some(asks.id), "and it is not the open one");
}

#[gpui_kit::test]
fn the_doors_of_the_strip_are_reached_and_pressed_from_the_keyboard(cx: &mut TestAppContext) {
    let mut desk = desk(2, cx);
    let first = desk.sessions[0].id;
    open_session(&desk.shell, desk.cx, first);
    onto_the_search_row(desk.cx);
    press(desk.cx, "enter");
    assert!(desk.has_a_dialog(), "Enter on the search opens the palette");
    press(desk.cx, "escape");
    assert!(
        has_focus(desk.cx, ids::STRIP_SEARCH),
        "and the keyboard is back"
    );
    press(desk.cx, "shift-tab");
    press(desk.cx, "enter");
    assert!(
        desk.sees(ids::NEW_SESSION_FORM),
        "the plus stands before it"
    );
    press(desk.cx, "escape");
    onto_the_search_row(desk.cx);
    press(desk.cx, "shift-tab");
    press(desk.cx, "shift-tab");
    assert!(
        has_focus(desk.cx, ids::pill(first)),
        "then the pills, one stop"
    );
    press(desk.cx, "shift-tab");
    press(desk.cx, "enter");
    assert!(desk.sees(ids::PROJECTS_POPOVER), "then the projects");
    press(desk.cx, "escape");
    assert!(!desk.sees(ids::PROJECTS_POPOVER));
    assert!(
        has_focus(desk.cx, ids::STRIP_PROJECTS),
        "the keyboard is back on the door it came from"
    );
    press(desk.cx, "shift-tab");
    assert!(has_focus(desk.cx, ids::STRIP_HOME));
    press(desk.cx, "enter");
    assert_eq!(desk.view(), CenterView::Home, "and Home is the first door");
}
