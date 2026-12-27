use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, BusSubscription, EventBus, EventId, PermissionDecision, Project,
    QuestionAnswer, SessionId, TaskSession, TraceEvent, TraceKind, TracePayload,
};
use ade_ui::cockpit::CenterView;
use ade_ui::triage::Matter;
use ade_ui::{Shell, ids, toasts};
use gpui_kit::{
    Entity, KeyDownEvent, KeyUpEvent, Keystroke, TestAppContext, VisualTestContext, px, size,
};

use super::keys::{bind, has_focus, press};
use super::wakeups::pass;
use super::{cockpit, feed, frame, open, project, session, trace};

pub const KEY: &str = "cmd-shift-a";
const UNTIL_THE_NEXT: usize = 24;
const MOST_STOPS: usize = 12;

pub struct Desk<'a> {
    pub shell: Entity<Shell>,
    pub replies: BusSubscription,
    pub cx: &'a mut VisualTestContext,
}

pub fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let bus = EventBus::new(256);
    let replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    Desk { shell, replies, cx }
}

pub fn asks(of: &TaskSession, request: &str, tool_says: &str) -> TraceEvent {
    trace(of, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
        request_id: request.to_owned(),
        tool: "Bash".to_owned(),
        detail: tool_says.to_owned(),
        asked: None,
        decision: None,
        settled: None,
    })
}

pub fn question(of: &TaskSession, request: &str) -> TraceEvent {
    let text = format!("Which one for {request}?");
    trace(of, TraceKind::Question, &text).with_payload(TracePayload::Question {
        request_id: request.to_owned(),
        question: text.clone(),
        options: ["One", "Two"].map(str::to_owned).to_vec(),
        several: None,
        answer: None,
        about: Vec::new(),
        settled: None,
    })
}

fn closed(mut card: TraceEvent) -> TraceEvent {
    match &mut card.payload {
        TracePayload::Permission { decision, .. } => *decision = Some(PermissionDecision::Deny),
        TracePayload::Question { answer, .. } => {
            *answer = Some(QuestionAnswer::Chosen { index: 0 });
        }
        other => panic!("no card: {other:?}"),
    }
    card.finished()
}

impl Desk<'_> {
    pub fn hears(&mut self, events: Vec<BusEvent>) {
        feed(&self.shell, self.cx, events);
    }

    pub fn tells(&mut self, event: TraceEvent) {
        self.hears(vec![BusEvent::Trace(Arc::new(event))]);
    }

    pub fn knows(&mut self, session: &TaskSession) {
        self.hears(vec![BusEvent::Session(Arc::new(session.clone()))]);
    }

    pub fn is_answered_in_the_terminal(&mut self, card: TraceEvent) {
        let mut session = cockpit(&self.shell, self.cx).read_with(self.cx, |cockpit, _| {
            TaskSession::clone(cockpit.state().session(card.session_id).unwrap())
        });
        session.agent_status = AgentStatus::Working;
        session.attention = None;
        self.tells(closed(card));
        self.knows(&session);
    }

    pub fn asking(&mut self, of: &Project, title: &str) -> TaskSession {
        let mut waiting = session(of, title, AgentStatus::NeedsYou);
        waiting.attention = Some("Asks something".to_owned());
        self.knows(&waiting);
        waiting
    }

    pub fn here(&mut self) -> Option<Matter> {
        self.shell
            .read_with(self.cx, |shell, cx| shell.triage().read(cx).here())
    }

    pub fn place(&mut self) -> Option<(usize, usize)> {
        self.shell
            .read_with(self.cx, |shell, cx| shell.triage().read(cx).place())
    }

    pub fn waiting(&mut self) -> Vec<Matter> {
        cockpit(&self.shell, self.cx).read_with(self.cx, |cockpit, _| cockpit.all_that_waits())
    }

    pub fn stands_at(&mut self) -> (CenterView, Option<SessionId>) {
        cockpit(&self.shell, self.cx).read_with(self.cx, |cockpit, _| {
            (cockpit.view(), cockpit.shown_session())
        })
    }

    pub fn goes_on(&mut self) {
        pass(UNTIL_THE_NEXT, self.cx);
        frame(self.cx);
    }

    pub fn presses(&mut self, key: &'static str, is_held: bool) {
        let keystroke = Keystroke::parse(key).unwrap();
        self.cx.simulate_event(KeyDownEvent {
            keystroke,
            is_held,
            prefer_character_input: false,
        });
        frame(self.cx);
    }

    pub fn lets_go_of(&mut self, key: &'static str) {
        let keystroke = Keystroke::parse(key).unwrap();
        self.cx.simulate_event(KeyUpEvent { keystroke });
        frame(self.cx);
    }

    pub fn walks_to(&mut self, card: EventId, action: &'static str) {
        let wanted = ids::permission_action(card, action);
        for _ in 0..MOST_STOPS {
            if has_focus(self.cx, wanted.clone()) {
                return;
            }
            press(self.cx, "tab");
        }
        panic!("Tab never comes to {action}");
    }

    pub fn last_line(&mut self) -> Option<String> {
        self.cx.update(|_, cx| {
            let shown = toasts::shown(cx);
            shown.first().map(|toast| toast.message().to_string())
        })
    }
}

pub fn two_questions<'a>(cx: &'a mut TestAppContext) -> (Desk<'a>, [TraceEvent; 3]) {
    let mut desk = desk(cx);
    let harbor = project("harbor_app");
    desk.hears(vec![BusEvent::Project(Arc::new(harbor.clone()))]);
    let cards = ["first", "second", "third"].map(|name| {
        let waiting = desk.asking(&harbor, name);
        let card = question(&waiting, name);
        desk.tells(card.clone());
        card
    });
    (desk, cards)
}
