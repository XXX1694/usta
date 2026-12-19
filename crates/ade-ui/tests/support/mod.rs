#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, BusSubscription, EventBus, Project, SessionId, SessionTask,
    Stage, Surface, TaskSession, TraceEvent, TraceKind, TracePayload, UserReply,
};
use ade_ui::Shell;
use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext as _, Entity, TestAppContext, VisualTestContext};

pub fn open(
    cx: &mut TestAppContext,
    bus: Option<EventBus>,
) -> (Entity<Shell>, &mut VisualTestContext) {
    open_rooted(cx, None, bus)
}

pub fn open_on<'a>(
    cx: &'a mut TestAppContext,
    bus: &EventBus,
) -> (Entity<Shell>, &'a mut VisualTestContext) {
    open_rooted(cx, Some(bus.subscribe()), Some(bus.clone()))
}

fn open_rooted(
    cx: &mut TestAppContext,
    subscription: Option<BusSubscription>,
    bus: Option<EventBus>,
) -> (Entity<Shell>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    let built = Rc::new(RefCell::new(None));
    let slot = built.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let shell = cx.new(|cx| Shell::new(subscription, bus, window, cx));
        *slot.borrow_mut() = Some(shell.clone());
        Root::new(shell, window, cx)
    });
    let shell = built
        .borrow_mut()
        .take()
        .expect("the window built its shell");
    (shell, cx)
}

pub fn feed(shell: &Entity<Shell>, cx: &mut VisualTestContext, events: Vec<BusEvent>) {
    let cockpit = shell.read_with(cx, |shell, _| shell.cockpit().clone());
    cockpit.update(cx, |cockpit, cx| {
        cockpit.receive(events.into_iter().map(BusRecv::Event).collect(), cx);
    });
    frame(cx);
}

pub fn frame(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.render_frame(cx));
}

pub fn open_session(shell: &Entity<Shell>, cx: &mut VisualTestContext, id: SessionId) {
    let cockpit = shell.read_with(cx, |shell, _| shell.cockpit().clone());
    cockpit.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
    frame(cx);
}

pub fn project(name: &str) -> Project {
    Project::new(name, format!("/work/{name}")).with_surfaces([Surface::IosSim, Surface::Android])
}

pub fn session(project: &Project, title: &str, status: AgentStatus) -> TaskSession {
    TaskSession::new(title, "Do the thing", project.root.clone())
        .with_project(project.id)
        .with_agent_status(status)
        .with_tasks(vec![SessionTask::new("First step")])
}

pub fn trace(session: &TaskSession, kind: TraceKind, summary: &str) -> TraceEvent {
    TraceEvent::new(session.id, Stage::Implementer, "claude", kind, summary)
}

pub fn command(session: &TaskSession, text: &str) -> TraceEvent {
    trace(session, TraceKind::Command, text)
        .with_payload(TracePayload::Command {
            command: text.to_owned(),
            exit_code: Some(0),
            output: String::new(),
        })
        .finished()
}

pub fn world() -> (Project, TaskSession, TaskSession, Vec<BusEvent>) {
    let harbor = project("harbor_app");
    let running = session(&harbor, "Biometric unlock", AgentStatus::Working);
    let ready = session(&harbor, "Currency picker", AgentStatus::ReadyForReview);
    let events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Session(Arc::new(running.clone())),
        BusEvent::Session(Arc::new(ready.clone())),
    ];
    (harbor, running, ready, events)
}

pub fn next_reply(subscription: &mut BusSubscription) -> UserReply {
    match subscription.try_recv() {
        Some(BusRecv::Event(BusEvent::Reply(reply))) => (*reply).clone(),
        other => panic!("expected a reply on the bus, got {other:?}"),
    }
}

pub fn cockpit(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
) -> Entity<ade_ui::cockpit::Cockpit> {
    shell.read_with(cx, |shell, _| shell.cockpit().clone())
}

pub fn use_plain_shell(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    cx.executor().allow_parking();
    cx.update(|_, cx| ade_ui::terminal::bind_keys(cx));
    let cockpit = cockpit(shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit
            .terminals()
            .update(cx, |terminals, _| terminals.set_shell("/bin/sh"));
    });
}

pub fn wait_until(
    cx: &mut VisualTestContext,
    what: &str,
    mut done: impl FnMut(&mut VisualTestContext) -> bool,
) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    loop {
        frame(cx);
        if done(cx) {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "timed out waiting for {what}"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}
