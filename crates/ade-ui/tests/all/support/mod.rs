pub mod agent;
pub mod answers;
pub mod board;
pub mod closing;
pub mod device;
pub mod failing;
pub mod fields;
pub mod forge;
pub mod heard;
pub mod history;
pub mod island;
pub mod kept;
pub mod keys;
pub mod mac;
pub mod newcomer;
pub mod pointer;
pub mod release_yard;
pub mod repo;
pub mod review;
pub mod scripted;
pub mod server;
pub mod services;
pub mod settings;
pub mod shelf;
pub mod stand;
pub mod stored;
pub mod tour;
pub mod triage;
pub mod tried;
pub mod wakeups;
pub mod wheel;
pub mod yard;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{
    AgentStatus, Asked, AskedKind, BusEvent, BusRecv, BusSubscription, DiffStat, EventBus, Project,
    SessionId, SessionTask, Stage, Surface, TaskSession, TaskState, TraceEvent, TraceKind,
    TracePayload, UserReply,
};
use ade_ui::terminal::TerminalView;
use ade_ui::{Shell, look, quit};
use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{App, AppContext as _, Entity, TestAppContext, VisualTestContext};

use self::closing::closes_with_the_test;
use crate::script::script;

const MEASURED_LOOK: &str = "USTA_MEASURED_LOOK";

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

fn wears_the_measured_look(cx: &mut App) {
    let asked = std::env::var(MEASURED_LOOK).ok();
    if let Some(asked) = asked.and_then(|id| look::named(&id)) {
        look::wear(asked, false, cx);
    }
}

fn open_rooted(
    cx: &mut TestAppContext,
    subscription: Option<BusSubscription>,
    bus: Option<EventBus>,
) -> (Entity<Shell>, &mut VisualTestContext) {
    ade_git::isolate();
    cx.update(gpui_kit::init);
    cx.update(fields::have_the_keys_of_a_mac);
    cx.update(wears_the_measured_look);
    let built = Rc::new(RefCell::new(None));
    let slot = built.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let shell = cx.new(|cx| Shell::new(subscription, bus, window, cx));
        *slot.borrow_mut() = Some(shell.clone());
        Root::new(shell, window, cx)
    });
    closes_with_the_test(cx);
    let shell = built
        .borrow_mut()
        .take()
        .expect("the window built its shell");
    starts_no_real_agent(&shell, cx);
    (shell, cx)
}

const SHELL_WITHOUT_AGENTS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/shell-without-agents"
);

fn starts_no_real_agent(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    cockpit(shell, cx).update(cx, |cockpit, cx| {
        cockpit
            .terminals()
            .update(cx, |terminals, _| terminals.set_shell(SHELL_WITHOUT_AGENTS));
    });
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
    for _ in 0..wakeups::UNTIL_IT_STANDS {
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        if asked == 0 {
            break;
        }
        cx.executor().advance_clock(wakeups::TICK);
        cx.run_until_parked();
        cx.update(|window, cx| window.render_frame(cx));
    }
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
    let mut step = SessionTask::new("First step");
    let mut diff = DiffStat::default();
    if status == AgentStatus::ReadyForReview {
        step.state = TaskState::Done;
        diff = DiffStat {
            added: 12,
            removed: 3,
            files: 1,
        };
    }
    TaskSession::new(title, "Do the thing", project.root.clone())
        .with_project(project.id)
        .with_agent_status(status)
        .with_tasks(vec![step])
        .with_diff(diff)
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

pub fn command_said(session: &TaskSession, text: &str, output: &str) -> TraceEvent {
    trace(session, TraceKind::Command, text)
        .with_payload(TracePayload::Command {
            command: text.to_owned(),
            exit_code: Some(0),
            output: output.to_owned(),
        })
        .finished()
}

pub fn asked_with_a_rule(text: &str) -> Asked {
    let mut asked = Asked::new(AskedKind::Command, text);
    asked.always = vec!["allows it without asking in this project".to_owned()];
    asked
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

pub fn quitting_warns(cockpit: &Entity<ade_ui::cockpit::Cockpit>, cx: &App) -> Option<String> {
    quit::parting_of(cockpit, quit::Why::Asked, cx).map(|parting| parting.note)
}

pub fn use_plain_shell(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    cx.executor().allow_parking();
    cx.update(|_, cx| ade_ui::terminal::bind_keys(cx));
    starts_no_real_agent(shell, cx);
}

const ONLY_A_HANG_TAKES: std::time::Duration = std::time::Duration::from_secs(120);

pub fn wait_until(
    cx: &mut VisualTestContext,
    what: &str,
    mut done: impl FnMut(&mut VisualTestContext) -> bool,
) {
    let deadline = std::time::Instant::now() + ONLY_A_HANG_TAKES;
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

pub fn wait_and_tell(
    cx: &mut VisualTestContext,
    what: &str,
    mut missing: impl FnMut(&mut VisualTestContext) -> Option<String>,
) {
    let deadline = std::time::Instant::now() + ONLY_A_HANG_TAKES;
    loop {
        frame(cx);
        let Some(missing) = missing(cx) else {
            return;
        };
        assert!(
            std::time::Instant::now() < deadline,
            "timed out waiting for {what}: {missing}"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

pub fn wait_for_words(
    cx: &mut VisualTestContext,
    wanted: &str,
    mut terminal: impl FnMut(&mut VisualTestContext) -> Option<Entity<TerminalView>>,
) {
    let deadline = std::time::Instant::now() + ONLY_A_HANG_TAKES;
    loop {
        frame(cx);
        let terminal = terminal(cx);
        let told = |view: &TerminalView| {
            let shown = view.screen_text().unwrap_or_default();
            let state = format!(
                "running {}, ended {}, signal {:?}, failure {:?}, grid {:?}, screen {shown:?}",
                view.is_running(),
                view.has_ended(),
                view.signal(),
                view.failure(),
                view.grid()
            );
            (shown.contains(wanted), state)
        };
        let told = terminal.map(|view| view.read_with(cx, |view, _| told(view)));
        if told.as_ref().is_some_and(|(has_come, _)| *has_come) {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "\"{wanted}\" never came, the terminal: {told:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

pub struct FakeAgent {
    script: std::path::PathBuf,
}

impl FakeAgent {
    fn note(&self, kind: &str) -> String {
        let mut path = self.script.clone().into_os_string();
        path.push(kind);
        std::fs::read_to_string(path).unwrap_or_default()
    }

    pub fn arguments(&self) -> String {
        self.note(".args").trim().to_owned()
    }

    pub fn session(&self) -> String {
        self.note(".session").trim().to_owned()
    }

    pub fn process(&self) -> String {
        self.note(".process").trim().to_owned()
    }

    pub fn models(&self) -> String {
        self.note(".models").trim().to_owned()
    }
}

pub fn use_fake_agent(
    shell: &Entity<Shell>,
    folder: &std::path::Path,
    cx: &mut VisualTestContext,
) -> FakeAgent {
    use_plain_shell(shell, cx);
    let agent = folder.join("fake-agent");
    let does = concat!(
        "printf '%s\\n' \"$*\" > \"$0.args\"\n",
        "printf '%s\\n' \"$$\" > \"$0.process\"\n",
        "printf '%s\\n' \"$USTA_SESSION\" > \"$0.session\"\n",
        "printf '%s %s\\n' \"$ANTHROPIC_DEFAULT_OPUS_MODEL\" \"$ANTHROPIC_DEFAULT_SONNET_MODEL\" > \"$0.models\"\n",
        "stty raw -echo\n",
        "printf 'ready\\n'\n",
        "exec cat -v",
    );
    script(&agent, does);
    let cockpit = cockpit(shell, cx);
    let program = agent.to_string_lossy().into_owned();
    cockpit.update(cx, |cockpit, cx| {
        cockpit
            .terminals()
            .update(cx, |terminals, _| terminals.set_shell(program));
    });
    FakeAgent { script: agent }
}

pub fn agent_screen(
    shell: &Entity<Shell>,
    session: SessionId,
    cx: &mut VisualTestContext,
) -> String {
    let cockpit = cockpit(shell, cx);
    cockpit.read_with(cx, |cockpit, cx| {
        cockpit
            .terminals()
            .read(cx)
            .agent(session)
            .and_then(|tab| tab.view.read(cx).screen_text())
            .unwrap_or_default()
    })
}

pub fn later(cx: &mut VisualTestContext) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(500));
}

pub fn agent_says(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    session: SessionId,
    mode: ade_core::PermissionMode,
) {
    let cockpit = cockpit(shell, cx);
    let mut said = cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(session).unwrap())
    });
    said.permission_mode = mode;
    said.agent_mode = Some(mode);
    said.touch();
    said.updated_at += chrono::Duration::milliseconds(5);
    said.heard_at = Some(said.updated_at);
    feed(
        shell,
        cx,
        vec![BusEvent::Session(std::sync::Arc::new(said))],
    );
}
