use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, EventId, SessionId, Store, TaskSession, TraceEvent, TraceKind,
    TracePayload,
};
use ade_ui::cockpit::Cockpit;
use ade_ui::{Shell, ids};
use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Pixels, ScrollDelta, TestAppContext, VisualTestContext, point, px};

use crate::support::agent::written;
use crate::support::keys::{has_focus, press};
use crate::support::{cockpit, command, feed, frame, open, open_session, project, session, trace};

const TURNS: usize = 120;
const IN_A_TURN: usize = 12;

pub struct Chat {
    pub session: TaskSession,
    pub events: Vec<TraceEvent>,
    pub store: Arc<Store>,
    pub shell: Entity<Shell>,
    pub cockpit: Entity<Cockpit>,
}

fn began() -> DateTime<Utc> {
    DateTime::from_timestamp(1_790_000_000, 0).unwrap()
}

pub fn spoken(of: &TaskSession, kind: TraceKind, words: String) -> TraceEvent {
    trace(of, kind, &words).with_payload(TracePayload::Text { text: words })
}

pub fn in_time(mut events: Vec<TraceEvent>) -> Vec<TraceEvent> {
    for (second, event) in events.iter_mut().enumerate() {
        let at = began() + TimeDelta::seconds(i64::try_from(second).unwrap());
        let is_left = event.awaits_user() || event.kind == TraceKind::Command && event.is_running();
        *event = event.clone().with_timestamps(at, (!is_left).then_some(at));
    }
    events
}

fn turn(of: &TaskSession, number: usize) -> Vec<TraceEvent> {
    let mut events = vec![spoken(of, TraceKind::Prompt, format!("task {number}"))];
    for step in 1..IN_A_TURN {
        events.push(match step % 4 {
            0 => command(of, "make test"),
            _ => spoken(of, TraceKind::Message, format!("words {number}.{step}")),
        });
    }
    events
}

pub fn launch(of: &TaskSession, task: &str) -> TraceEvent {
    trace(of, TraceKind::Subagent, task).with_payload(TracePayload::Tool {
        tool: "Agent".to_owned(),
        input: serde_json::json!({ "subagent_type": "builder", "description": task }),
        output: Some("Built it".to_owned()),
        status: ade_core::ToolStatus::Completed,
    })
}

fn chat(
    first: impl FnOnce(&TaskSession) -> Vec<TraceEvent>,
    cx: &mut TestAppContext,
) -> (Chat, &mut VisualTestContext) {
    chat_that(AgentStatus::Done, first, cx)
}

pub fn chat_that(
    is: AgentStatus,
    first: impl FnOnce(&TaskSession) -> Vec<TraceEvent>,
    cx: &mut TestAppContext,
) -> (Chat, &mut VisualTestContext) {
    let told = |of: &TaskSession| {
        let turns = (0..TURNS).flat_map(|number| turn(of, number));
        first(of).into_iter().chain(turns).collect()
    };
    chat_of(is, told, cx)
}

pub fn chat_of(
    is: AgentStatus,
    told: impl FnOnce(&TaskSession) -> Vec<TraceEvent>,
    cx: &mut TestAppContext,
) -> (Chat, &mut VisualTestContext) {
    let harbor = project("harbor_app");
    let ended = session(&harbor, "Biometric unlock", is);
    let events = in_time(told(&ended));
    let known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(ended.clone())),
    ];
    let store = Arc::new(Store::open_in_memory().unwrap());
    store.record(&known).unwrap();
    let told = events.iter().cloned();
    let told: Vec<_> = told.map(|event| BusEvent::Trace(Arc::new(event))).collect();
    store.record(&told).unwrap();
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(Arc::clone(&store), cx));
    feed(&shell, cx, known);
    open_session(&shell, cx, ended.id);
    frame(cx);
    frame(cx);
    let chat = Chat {
        session: ended,
        events,
        store,
        shell,
        cockpit,
    };
    (chat, cx)
}

impl Chat {
    pub fn rows(&self, cx: &mut VisualTestContext) -> usize {
        self.cockpit.read_with(cx, |cockpit, _| {
            cockpit.state().timeline(self.session.id).unwrap().len()
        })
    }

    pub fn has_earlier(&self, cx: &mut VisualTestContext) -> bool {
        self.cockpit
            .read_with(cx, |cockpit, _| cockpit.has_earlier(self.session.id))
    }

    pub fn goes_to_the_beginning(&self, cx: &mut VisualTestContext) {
        press(cx, "cmd-l");
        while !has_focus(cx, ids::FEED_KEYS) {
            press(cx, "shift-tab");
        }
        press(cx, "home");
        frame(cx);
        frame(cx);
        assert!(!self.has_earlier(cx));
    }

    fn first(&self, words: &str) -> EventId {
        let said = |event: &&TraceEvent| event.summary == words;
        self.events.iter().find(said).unwrap().id
    }

    fn scrolls(&self, by: f32, cx: &mut VisualTestContext) {
        cx.update(|window, cx| {
            let delta = ScrollDelta::Pixels(point(px(0.), px(by)));
            window.scroll(ids::SESSION_TIMELINE, delta, cx);
        });
    }

    fn in_sight(&self, cx: &mut VisualTestContext) -> Vec<(EventId, Pixels)> {
        cx.update(|window, _| {
            let view = window.find(ids::SESSION_TIMELINE).bounds();
            let texts = self.events.iter();
            let texts = texts.filter(|event| event.kind == TraceKind::Message);
            let found = texts.filter_map(|event| {
                let bounds = window.try_find(ids::timeline_event(event.id))?.bounds();
                (bounds.top() >= view.top() && bounds.bottom() <= view.bottom())
                    .then(|| (event.id, bounds.top()))
            });
            found.collect()
        })
    }
}

fn whole(id: SessionId, store: &Store) -> usize {
    let events = store.trace_events(id).unwrap().into_iter().map(Arc::new);
    ade_core::Timeline::from_events(events).len()
}

#[gpui_kit::test]
fn a_long_chat_opens_with_its_end_and_the_rest_comes_with_scrolling(cx: &mut TestAppContext) {
    let (chat, cx) = chat(|_| Vec::new(), cx);
    let all = whole(chat.session.id, &chat.store);
    let opened = chat.rows(cx);
    assert!(opened * 3 < all, "{opened} of {all}");
    assert!(chat.has_earlier(cx));
    let last = chat
        .events
        .iter()
        .rfind(|event| event.kind == TraceKind::Message);
    let seen = chat.in_sight(cx);
    assert_eq!(seen.last().map(|(id, _)| *id), last.map(|event| event.id));

    let (mut grown, first) = (0, chat.first("words 0.1"));
    for _ in 0..500 {
        let rows = chat.rows(cx);
        chat.scrolls(500., cx);
        frame(cx);
        let before = chat.in_sight(cx);
        frame(cx);
        frame(cx);
        let after = chat.in_sight(cx);
        assert_eq!(before, after, "the text stands still under the reader");
        grown += usize::from(chat.rows(cx) > rows);
        if before.first().is_some_and(|(id, _)| *id == first) {
            break;
        }
    }
    assert!(grown > 2, "{grown} pages came one by one");
    assert!(!chat.has_earlier(cx));
    assert_eq!(chat.rows(cx), all, "every row is there");
}

#[gpui_kit::test]
fn the_prompts_before_the_page_can_be_recalled(cx: &mut TestAppContext) {
    let (chat, cx) = chat(|_| Vec::new(), cx);
    let opened = chat.rows(cx);
    cx.update(|window, cx| window.click(ids::COMPOSER, cx));
    let mut texts = Vec::new();
    for _ in 0..TURNS {
        cx.update(|window, cx| window.press("up", cx));
        frame(cx);
        texts.push(written(&chat.shell, cx));
    }
    let expected: Vec<String> = (0..TURNS).rev().map(|it| format!("task {it}")).collect();
    assert_eq!(texts, expected);
    assert_eq!(chat.rows(cx), opened, "nothing had to be read for it");
}

#[gpui_kit::test]
fn what_leads_far_back_finds_its_place(cx: &mut TestAppContext) {
    let mut agent = None;
    let (chat, cx) = chat(
        |of| {
            let launched = launch(of, "Add the button");
            agent = Some(launched.id);
            let mut step = command(of, "make");
            step.parent_id = agent;
            let asks = spoken(of, TraceKind::Prompt, "first".to_owned());
            vec![asks, launched, step]
        },
        cx,
    );
    let agent = agent.unwrap();
    let view = chat.shell.read_with(cx, |shell, _| shell.session().clone());
    assert!(cx.update(|window, _| window.try_find(ids::subagent(agent)).is_none()));
    let knows = |cockpit: &Cockpit| cockpit.team().unwrap().launch_of(agent).is_some();
    assert!(chat.cockpit.read_with(cx, |cockpit, _| knows(cockpit)));
    assert!(view.update(cx, |view, cx| view.go_to(agent, cx)));
    frame(cx);
    frame(cx);
    assert!(cx.update(|window, _| window.find(ids::subagent(agent)).visible()));
}

#[gpui_kit::test]
fn the_home_key_goes_to_the_very_beginning(cx: &mut TestAppContext) {
    let (chat, cx) = chat(|_| Vec::new(), cx);
    chat.goes_to_the_beginning(cx);
    let first = chat.first("words 0.1");
    assert_eq!(chat.in_sight(cx).first().map(|(id, _)| *id), Some(first));
    assert_eq!(chat.rows(cx), whole(chat.session.id, &chat.store));
}

#[gpui_kit::test]
fn a_chat_that_was_trimmed_while_open_can_be_read_back(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let live = session(&harbor, "Biometric unlock", AgentStatus::Idle);
    let said = |number: usize| spoken(&live, TraceKind::Message, format!("words {number}"));
    let events = in_time((0..1_800).map(said).collect());
    let mut known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(live.clone())),
    ];
    let told = events.iter().cloned();
    known.extend(told.map(|event| BusEvent::Trace(Arc::new(event))));
    let store = Arc::new(Store::open_in_memory().unwrap());
    store.record(&known).unwrap();
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(Arc::clone(&store), cx));
    feed(&shell, cx, known);
    open_session(&shell, cx, live.id);
    frame(cx);
    let rows = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit.state().timeline(live.id).unwrap().len()
        })
    };
    assert!(rows(cx) < 1_500, "{}", rows(cx));

    press(cx, "cmd-l");
    while !has_focus(cx, ids::FEED_KEYS) {
        press(cx, "shift-tab");
    }
    press(cx, "home");
    frame(cx);
    frame(cx);
    assert_eq!(rows(cx), 1_800);
    assert!(cx.update(|window, _| window.find(ids::timeline_event(events[0].id)).visible()));

    let later = spoken(&live, TraceKind::Message, "one more".to_owned());
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(later))]);
    assert_eq!(rows(cx), 1_801, "nothing goes from under the reader");
    assert!(cx.update(|window, _| window.find(ids::timeline_event(events[0].id)).visible()));
}

#[gpui_kit::test]
fn settings_say_what_the_history_weighs(cx: &mut TestAppContext) {
    let (chat, cx) = chat(|_| Vec::new(), cx);
    chat.cockpit
        .update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    frame(cx);
    assert!(cx.update(|window, _| window.try_find(ids::SETTINGS_HISTORY).is_some()));
}

#[gpui_kit::test]
fn what_was_missed_is_read_again_without_a_gap(cx: &mut TestAppContext) {
    let (chat, cx) = chat(|_| Vec::new(), cx);
    chat.goes_to_the_beginning(cx);
    let missed: Vec<_> = (0..100)
        .map(|number| {
            spoken(
                &chat.session,
                TraceKind::Message,
                format!("missed {number}"),
            )
        })
        .map(|event| BusEvent::Trace(Arc::new(event)))
        .collect();
    chat.store.record(&missed).unwrap();
    chat.cockpit.update(cx, |cockpit, cx| {
        cockpit.receive(vec![BusRecv::Lagged(100)], cx);
    });
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    frame(cx);
    assert_eq!(chat.rows(cx), whole(chat.session.id, &chat.store));
    assert!(!chat.has_earlier(cx));
}
