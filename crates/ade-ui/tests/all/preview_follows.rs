use std::sync::Arc;
use std::time::Duration;

use ade_bridge::{Asked, Caller, Tools as _};
use ade_core::{BusEvent, EventBus, SessionId, Stage, Surface, TaskSession, TraceEvent, TraceKind};
use ade_mcp::Toolbox;
use ade_ui::Shell;
use ade_ui::cockpit::{Cockpit, PanelTab};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::device::{Notes, TwoPhones};
use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, frame, open_on, open_session, wait_until, world};

const IPHONE: &str = "ios:sim-1";
const PIXEL: &str = "android:emu-1";
const STANDS: usize = 40;

struct Desk<'a> {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    toolbox: Toolbox,
    session: TaskSession,
    calls: usize,
    _home: TempDir,
    cx: &'a mut VisualTestContext,
}

fn call(toolbox: &Toolbox, session: SessionId, id: &str, tool: &str, arguments: Value) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let asked = Asked {
        session,
        tool: tool.to_owned(),
        arguments,
        tool_use: Some(id.to_owned()),
    };
    let reply = runtime.block_on(toolbox.answer(asked));
    assert!(!reply.failed, "{}", reply.text);
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(256);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    let (_, session, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, session.id);
    let notes = Notes::default();
    notes.show_a_phone_screen();
    let toolbox = Toolbox::on(bus, home.path(), Arc::new(TwoPhones { notes }));
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.use_tools(toolbox.clone(), None, cx);
        cockpit.show_panel(PanelTab::Preview, cx);
    });
    let mut desk = Desk {
        shell,
        cockpit,
        toolbox,
        session,
        calls: 0,
        _home: home,
        cx,
    };
    for device in [IPHONE, PIXEL] {
        desk.agent(None, "device_start", json!({ "device": device }));
    }
    let id = desk.session.id;
    wait_until(desk.cx, "both phones", |cx| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.device_surfaces(id).len())
            == 2
    });
    desk
}

impl Desk<'_> {
    fn agent(&mut self, who: Option<&str>, tool: &str, arguments: Value) {
        self.calls += 1;
        let id = format!("toolu_{}", self.calls);
        let by = Caller {
            agent: who.map(str::to_owned),
            kind: who.map(|_| "qa".to_owned()),
        };
        self.toolbox.heard(self.session.id, &id, by);
        call(&self.toolbox, self.session.id, &id, tool, arguments);
    }

    fn acts(&mut self, who: Option<&str>, device: &str) {
        let surface = if device == IPHONE {
            Surface::IosSim
        } else {
            Surface::Android
        };
        self.agent(
            who,
            "device_key",
            json!({ "device": device, "key": "enter" }),
        );
        let who = who.map(str::to_owned);
        let session = self.session.clone();
        wait_until(self.cx, "the act to be heard", |cx| {
            self.cockpit
                .read_with(cx, |cockpit, _| cockpit.agents_on(&session, surface))
                .contains(&who)
        });
    }

    fn passes(&mut self, seconds: u64) {
        self.cx
            .executor()
            .advance_clock(Duration::from_secs(seconds));
        self.cx.run_until_parked();
        frame(self.cx);
    }

    fn shown(&mut self) -> Option<Surface> {
        self.cockpit
            .read_with(self.cx, |cockpit, _| cockpit.active_surface())
    }

    fn picks(&mut self, surface: Surface) {
        self.cockpit
            .update(self.cx, |cockpit, cx| cockpit.show_surface(surface, cx));
    }

    fn coming(&mut self) -> usize {
        let panel = self
            .shell
            .read_with(self.cx, |shell, _| shell.panel().clone());
        panel.read_with(self.cx, |panel, cx| {
            let screens = panel.screens(self.session.id).into_iter();
            screens.filter(|screen| screen.read(cx).is_coming()).count()
        })
    }

    fn asks_again(&mut self) {
        let prompt = TraceEvent::new(
            self.session.id,
            Stage::Direct,
            "you",
            TraceKind::Prompt,
            "And now the Pixel",
        );
        let told = vec![BusEvent::Trace(Arc::new(prompt.finished()))];
        feed(&self.shell, self.cx, told);
    }
}

#[gpui_kit::test]
fn the_preview_goes_with_the_agent_from_phone_to_phone(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.acts(None, IPHONE);
    desk.passes(3);
    assert_eq!(desk.shown(), Some(Surface::IosSim));
    desk.acts(None, PIXEL);
    assert_eq!(desk.shown(), Some(Surface::Android));
}

#[gpui_kit::test]
fn the_next_phone_comes_out_of_the_one_before_and_then_nothing_moves(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.acts(None, IPHONE);
    desk.passes(3);
    assert_eq!(desk.coming(), 0, "the first one comes by itself");
    desk.picks(Surface::Android);
    pass(1, desk.cx);
    assert_eq!(desk.coming(), 1);
    pass(STANDS, desk.cx);
    assert_eq!(desk.coming(), 0);

    desk.cx.update(|_, cx| cx.set_reduce_motion(true));
    desk.picks(Surface::IosSim);
    pass(1, desk.cx);
    assert_eq!(desk.coming(), 0, "with reduce motion it is there at once");
}

#[gpui_kit::test]
fn a_tab_the_person_picked_stays_until_the_next_message(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.acts(None, IPHONE);
    desk.picks(Surface::IosSim);
    desk.passes(5);
    desk.acts(None, PIXEL);
    assert_eq!(desk.shown(), Some(Surface::IosSim));
    let session = desk.session.clone();
    let there = desk.cockpit.read_with(desk.cx, |cockpit, _| {
        cockpit.agents_on(&session, Surface::Android)
    });
    assert_eq!(
        there,
        [None],
        "the other tab does not say where the agent is"
    );

    desk.asks_again();
    assert_eq!(
        desk.shown(),
        Some(Surface::IosSim),
        "a message alone moves it"
    );
    desk.passes(40);
    desk.acts(None, PIXEL);
    assert_eq!(desk.shown(), Some(Surface::Android));
}

#[gpui_kit::test]
fn two_agents_leave_the_picture_where_it_is_and_sign_both_tabs(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.acts(None, IPHONE);
    desk.passes(3);
    let first = desk.shown();
    for _ in 0..3 {
        desk.acts(Some("qa-1"), PIXEL);
        desk.passes(4);
        assert_eq!(desk.shown(), first, "the picture jumped");
        desk.acts(None, IPHONE);
        desk.passes(4);
    }
    let session = desk.session.clone();
    let on = |desk: &mut Desk<'_>, surface| {
        desk.cockpit
            .read_with(desk.cx, |cockpit, _| cockpit.agents_on(&session, surface))
    };
    assert_eq!(on(&mut desk, Surface::IosSim), [None]);
    assert_eq!(on(&mut desk, Surface::Android), [Some("qa-1".to_owned())]);
    desk.passes(60);
    assert!(
        on(&mut desk, Surface::Android).is_empty(),
        "nobody is there any more"
    );
}
