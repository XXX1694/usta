use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession, TraceKind, TracePayload};
use ade_devices::live::{Grip, Live, Memory, Picture, Source};
use ade_ui::cockpit::PanelTab;
use ade_ui::glass::{Glass, Screen, Way};
use ade_ui::{Shell, ids, shortcuts};
use gpui_kit::base::test_support::{registered_paths, texts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AppContext as _, ElementId, Entity, Focusable as _, Modifiers, MouseButton, TestAppContext,
    VisualTestContext, px, size,
};

use crate::support::closing::closes_with_the_test;
use crate::support::{
    cockpit, command, feed as feed_all, open, open_session, project, session, trace,
};

const SAID: &str = "The basket shows the right total now.";

fn is_in_the_list(path: &[ElementId]) -> bool {
    path.contains(&ids::SIDEBAR_GROUPS.into())
}

struct Desk<'a> {
    shell: Entity<Shell>,
    resting: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    cx.update(|_, cx| shortcuts::bind_keys(cx));
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let resting = session(&harbor, "Currency picker", AgentStatus::Idle);
    let other = session(&harbor, "Biometric unlock", AgentStatus::ReadyForReview);
    let said = trace(&resting, TraceKind::Message, "Done")
        .with_payload(TracePayload::Text {
            text: SAID.to_owned(),
        })
        .finished();
    feed_all(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(resting.clone())),
            BusEvent::Session(Arc::new(other)),
            BusEvent::Trace(Arc::new(said)),
        ],
    );
    open_session(&shell, cx, resting.id);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Preview, cx));
    let mut desk = Desk { shell, resting, cx };
    desk.rest();
    desk
}

impl Desk<'_> {
    fn rest(&mut self) {
        for _ in 0..80 {
            self.cx.executor().advance_clock(Duration::from_millis(25));
            self.cx.update(|window, cx| window.simulate_next_frame(cx));
            self.cx.run_until_parked();
        }
    }

    fn drawn_last(&mut self) -> (bool, bool) {
        self.cx.update(|window, _| {
            let texts = texts(window);
            let chat = texts.iter().any(|text| text.text().contains("basket"));
            let sidebar = texts.iter().any(|text| is_in_the_list(text.path()));
            (chat, sidebar)
        })
    }

    fn is_as_fresh_as_a_full_redraw(&mut self, after: &str) {
        self.cx.run_until_parked();
        let kept = self.cx.update(|window, _| registered_paths(window));
        self.cx.update(|window, cx| window.render_frame(cx));
        let drawn = self.cx.update(|window, _| registered_paths(window));
        let lines = |paths: &str| {
            let lines = paths.split("], [").map(str::to_owned);
            lines.collect::<std::collections::BTreeSet<String>>()
        };
        let (kept, drawn) = (lines(&kept), lines(&drawn));
        let gone: Vec<_> = kept.difference(&drawn).collect();
        let missing: Vec<_> = drawn.difference(&kept).collect();
        assert!(
            gone.is_empty() && missing.is_empty(),
            "a column was stale after {after}: too much {gone:#?}, too little {missing:#?}"
        );
    }

    fn told(&mut self, status: AgentStatus) {
        let mut now = self.resting.clone();
        now.agent_status = status;
        now.touch();
        now.updated_at += chrono::Duration::milliseconds(5);
        self.publish(vec![BusEvent::Session(Arc::new(now))]);
    }

    fn publish(&mut self, events: Vec<BusEvent>) {
        let cockpit = cockpit(&self.shell, self.cx);
        cockpit.update(self.cx, |cockpit, cx| {
            let events = events.into_iter().map(ade_core::BusRecv::Event).collect();
            cockpit.receive(events, cx);
        });
        self.cx.run_until_parked();
    }

    fn id(&self) -> SessionId {
        self.resting.id
    }
}

#[gpui_kit::test]
fn the_panel_draws_without_the_chat_and_the_sidebar(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.cx.update(|window, cx| window.render_frame(cx));
    assert_eq!(desk.drawn_last(), (true, true), "a full redraw draws all");

    let panel = desk
        .shell
        .read_with(desk.cx, |shell, _| shell.panel().clone());
    panel.update(desk.cx, |_, cx| cx.notify());
    desk.cx.run_until_parked();
    assert_eq!(desk.drawn_last(), (false, false), "both columns are kept");

    let sidebar = desk
        .shell
        .read_with(desk.cx, |shell, _| shell.sidebar().clone());
    sidebar.update(desk.cx, |_, cx| cx.notify());
    desk.cx.run_until_parked();
    assert_eq!(desk.drawn_last(), (false, true));
}

#[gpui_kit::test]
fn what_happens_in_the_session_reaches_both_columns(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let resting = desk.resting.clone();
    desk.publish(vec![BusEvent::Trace(Arc::new(command(
        &resting,
        "cargo test",
    )))]);
    assert_eq!(desk.drawn_last(), (true, true));
    desk.is_as_fresh_as_a_full_redraw("a new step");
    desk.told(AgentStatus::Working);
    desk.is_as_fresh_as_a_full_redraw("the agent began to work");
    let sees = |desk: &mut Desk<'_>, id: &'static str| {
        desk.cx.update(|window, _| window.try_find(id).is_some())
    };
    assert!(sees(&mut desk, ids::SESSION_THINKING));
    desk.told(AgentStatus::Idle);
    assert!(!sees(&mut desk, ids::SESSION_THINKING));
    desk.is_as_fresh_as_a_full_redraw("the agent came to rest");

    let cockpit = cockpit(&desk.shell, desk.cx);
    let id = desk.id();
    cockpit.update(desk.cx, |cockpit, cx| cockpit.toggle_pin(id, cx));
    desk.is_as_fresh_as_a_full_redraw("a pin");
    cockpit.update(desk.cx, |cockpit, cx| cockpit.toggle_sidebar(cx));
    desk.is_as_fresh_as_a_full_redraw("the sidebar was hidden");
    cockpit.update(desk.cx, |cockpit, cx| cockpit.toggle_sidebar(cx));
    desk.is_as_fresh_as_a_full_redraw("the sidebar came back");
    let terminals = cockpit.read_with(desk.cx, |cockpit, _| cockpit.terminals().clone());
    terminals.update(desk.cx, |_, cx| cx.notify());
    desk.cx.run_until_parked();
    assert!(desk.drawn_last().0, "the chat reads whether its agent runs");
}

#[gpui_kit::test]
fn the_fields_draw_every_letter_and_every_blink(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let composer = desk.shell.read_with(desk.cx, |shell, cx| {
        shell.session().read(cx).composer().clone()
    });
    composer.update_in(desk.cx, |composer, window, cx| composer.focus(window, cx));
    desk.rest();
    desk.cx.simulate_input("hello");
    assert!(desk.drawn_last().0, "a letter in the message box");
    desk.is_as_fresh_as_a_full_redraw("typing");
    composer.update(desk.cx, |_, cx| cx.notify());
    desk.cx.run_until_parked();
    assert_eq!(
        desk.drawn_last(),
        (true, false),
        "the caret blinks in the chat"
    );
}

#[gpui_kit::test]
fn ages_grow_while_nothing_else_happens(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let panel = desk
        .shell
        .read_with(desk.cx, |shell, _| shell.panel().clone());
    panel.update(desk.cx, |_, cx| cx.notify());
    desk.cx.run_until_parked();
    assert_eq!(desk.drawn_last(), (false, false));
    desk.cx.executor().advance_clock(Duration::from_secs(21));
    desk.cx.run_until_parked();
    assert_eq!(desk.drawn_last(), (false, true), "only the ages are drawn");
}

#[gpui_kit::test]
fn a_pointer_over_a_row_and_a_dragged_border_are_seen(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let id = desk.id();
    let row = desk
        .cx
        .update(|window, _| window.find(ids::sidebar_session(id)).bounds());
    desk.cx
        .simulate_mouse_move(row.center(), None, Modifiers::none());
    desk.cx.run_until_parked();
    assert!(desk.drawn_last().1, "the row under the pointer is drawn");
    desk.rest();

    let before = desk
        .cx
        .update(|window, _| window.find(ids::SESSION_TIMELINE).bounds());
    let border = gpui_kit::point(before.left(), px(500.));
    let none = Modifiers::none();
    desk.cx.simulate_mouse_down(border, MouseButton::Left, none);
    for step in 1..=4 {
        let to = border + gpui_kit::point(px(12. * step as f32), px(0.));
        desk.cx.simulate_mouse_move(to, MouseButton::Left, none);
    }
    let to = border + gpui_kit::point(px(48.), px(0.));
    desk.cx.simulate_mouse_up(to, MouseButton::Left, none);
    desk.rest();
    let after = desk
        .cx
        .update(|window, _| window.find(ids::SESSION_TIMELINE).bounds());
    assert!(
        after.left() > before.left() + px(30.),
        "{before:?} {after:?}"
    );
    desk.is_as_fresh_as_a_full_redraw("a dragged border");
}

struct Beside {
    shell: Entity<Shell>,
    screen: Entity<Screen>,
}

impl gpui_kit::Render for Beside {
    fn render(
        &mut self,
        _: &mut gpui_kit::Window,
        _: &mut gpui_kit::Context<Self>,
    ) -> impl gpui_kit::IntoElement {
        use gpui_kit::prelude::*;

        gpui_kit::div()
            .size_full()
            .flex()
            .child(gpui_kit::div().flex_1().child(self.shell.clone()))
            .child(
                gpui_kit::div()
                    .w(px(300.))
                    .h_full()
                    .child(self.screen.clone()),
            )
    }
}

#[gpui_kit::test]
fn a_picture_of_a_device_leaves_the_columns_alone(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    cx.update(|cx| {
        gpui_kit::init(cx);
        shortcuts::bind_keys(cx);
    });
    let (live, feed) = Live::open("", Source::best("A test", Grip::default()), |_, _| Ok(()));
    let slot = std::rc::Rc::new(std::cell::RefCell::new(None));
    let built = std::rc::Rc::clone(&slot);
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let shell = cx.new(|cx| Shell::new(None, None, window, cx));
        let glass = Glass::through(Way::Best);
        let screen = cx.new(|cx| Screen::new("phone", "ios", live, &glass, window, cx));
        *built.borrow_mut() = Some((shell.clone(), screen.clone()));
        let beside = cx.new(|_| Beside { shell, screen });
        gpui_kit::base::Root::new(beside, window, cx)
    });
    closes_with_the_test(cx);
    let (shell, screen) = slot.borrow_mut().take().unwrap();
    let harbor = project("harbor_app");
    let resting = session(&harbor, "Currency picker", AgentStatus::Idle);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(resting)),
    ];
    feed_all(&shell, cx, events);
    let memory = Arc::new(Memory::blank(64 * 64 * 4).unwrap());
    feed.show(Picture::rgba(memory, (64, 64), 256).unwrap());
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while screen.read_with(cx, |screen, _| screen.number()).is_none() {
        assert!(std::time::Instant::now() < deadline, "no picture");
        std::thread::sleep(Duration::from_millis(2));
        cx.run_until_parked();
    }
    let ages = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let texts = texts(window);
            let ages = texts.iter().filter(|text| is_in_the_list(text.path()));
            ages.count()
        })
    };
    assert_eq!(ages(cx), 0, "the sidebar was drawn again for a picture");
    cx.update(|window, cx| window.render_frame(cx));
    assert_eq!(ages(cx), 1);
    let focus = screen.read_with(cx, |screen, cx| screen.focus_handle(cx));
    assert!(!cx.update(|window, _| focus.is_focused(window)));
}

fn has_a_lower_edge(desk: &mut Desk<'_>) -> bool {
    desk.cx
        .update(|window, _| window.try_find(ids::SIDEBAR_EDGE).is_some())
}

fn with_more_sessions(count: usize, desk: &mut Desk<'_>) {
    let harbor = project("harbor_app");
    let mut events = vec![BusEvent::Project(Arc::new(harbor.clone()))];
    events.extend((0..count).map(|at| {
        let more = session(&harbor, &format!("More work {at}"), AgentStatus::Idle);
        BusEvent::Session(Arc::new(more))
    }));
    desk.publish(events);
}

#[gpui_kit::test]
fn a_list_that_outgrows_the_window_gets_its_lower_edge_by_itself(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    assert!(!has_a_lower_edge(&mut desk), "two sessions fit");
    with_more_sessions(48, &mut desk);
    desk.rest();
    assert!(has_a_lower_edge(&mut desk), "nobody touched the list since");
}

#[gpui_kit::test]
fn a_window_made_shorter_or_taller_moves_the_lower_edge_at_once(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    with_more_sessions(6, &mut desk);
    desk.rest();
    assert!(!has_a_lower_edge(&mut desk), "eight sessions fit");
    desk.cx.simulate_resize(size(px(1440.), px(420.)));
    assert!(has_a_lower_edge(&mut desk), "the list is cut now");
    desk.cx.simulate_resize(size(px(1440.), px(900.)));
    assert!(!has_a_lower_edge(&mut desk), "all of it is in sight again");
}

#[gpui_kit::test]
fn a_screen_reader_hears_the_columns_that_rest(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.cx.simulate_accessibility_activation();
    desk.cx.update(|window, cx| window.render_frame(cx));
    let hears = |desk: &mut Desk<'_>| {
        let tree = desk.cx.update(|window, _| window.debug_a11y_tree_json());
        tree.is_some_and(|tree| tree.contains("Biometric unlock"))
    };
    assert!(hears(&mut desk), "a full redraw");
    let panel = desk
        .shell
        .read_with(desk.cx, |shell, _| shell.panel().clone());
    panel.update(desk.cx, |_, cx| cx.notify());
    desk.cx.run_until_parked();
    assert!(hears(&mut desk), "only the panel was drawn");
}
