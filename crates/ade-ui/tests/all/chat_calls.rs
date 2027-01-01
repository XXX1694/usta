use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, EventId, Store, TaskSession, ToolStatus, TraceEvent, TraceKind,
    TracePayload,
};
use ade_ui::shortcuts::ShowMcpCalls;
use ade_ui::{SessionView, Shell, ids};
use ade_words::{Tongue, here};
use chrono::{DateTime, TimeDelta};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::json;

use crate::pages::spoken;
use crate::support::agent::settle;
use crate::support::keys::{bind, press};
use crate::support::pointer::bounds;
use crate::support::settings::choose;
use crate::support::{cockpit, feed, frame, open, open_session, project, session, wait_until};

const TURNS: usize = 240;
const OF_GITHUB: usize = 4;
const FAILS: usize = 24;
const OF_USTA: usize = 10;
const OF_THE_MENU_ALL: usize = 1;
const OF_THE_MENU_USTA: usize = 3;

pub struct Chat<'a> {
    pub shell: Entity<Shell>,
    pub view: Entity<SessionView>,
    pub of: TaskSession,
    pub calls: Vec<(EventId, &'static str, bool)>,
    pub cx: &'a mut VisualTestContext,
}

pub fn call(of: &TaskSession, tool: &str, status: ToolStatus) -> TraceEvent {
    let event = crate::support::trace(of, TraceKind::ToolCall, tool);
    event.with_payload(TracePayload::Tool {
        tool: tool.to_owned(),
        input: json!({ "query": "splits" }),
        output: Some("7".to_owned()),
        status,
    })
}

fn turn(of: &TaskSession, number: usize) -> Vec<(TraceEvent, i64)> {
    let mut told = vec![(spoken(of, TraceKind::Prompt, format!("task {number}")), 0)];
    if number % FAILS == 6 {
        let failed = call(of, "github: add_comment", ToolStatus::Failed);
        told.push((failed, 400));
    } else if number.is_multiple_of(OF_GITHUB) {
        let found = call(of, "github: search_issues", ToolStatus::Completed);
        told.push((found, 1_200));
    }
    if number % OF_USTA == 5 {
        told.push((call(of, "usta: device_tap", ToolStatus::Completed), 200));
    }
    told.push((spoken(of, TraceKind::Message, format!("done {number}")), 0));
    told
}

pub fn chat(cx: &mut TestAppContext) -> Chat<'_> {
    let harbor = project("harbor_app");
    let of = session(&harbor, "Biometric unlock", AgentStatus::Idle);
    let known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(of.clone())),
    ];
    let store = Arc::new(Store::open_in_memory().unwrap());
    store.record(&known).unwrap();
    let told = (0..TURNS).flat_map(|number| turn(&of, number));
    let told: Vec<TraceEvent> = told
        .enumerate()
        .map(|(second, (event, lasted))| {
            let at = DateTime::from_timestamp(1_790_000_000 + second as i64, 0).unwrap();
            event.with_timestamps(at, Some(at + TimeDelta::milliseconds(lasted)))
        })
        .collect();
    let calls = told.iter().filter_map(|event| match &event.payload {
        TracePayload::Tool { tool, status, .. } => {
            let server = tool.split_once(": ").map(|(server, _)| server)?;
            let server = ["github", "usta"].into_iter().find(|it| *it == server)?;
            Some((event.id, server, *status == ToolStatus::Failed))
        }
        _ => None,
    });
    let calls: Vec<(EventId, &'static str, bool)> = calls.collect();
    let told: Vec<BusEvent> = told
        .into_iter()
        .map(|event| BusEvent::Trace(Arc::new(event)))
        .collect();
    store.record(&told).unwrap();
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(store, cx));
    feed(&shell, cx, known);
    open_session(&shell, cx, of.id);
    let view = shell.read_with(cx, |shell, _| shell.session().clone());
    wait_until(cx, "the last page of the chat", |cx| {
        view.read_with(cx, |view, _| view.row_count() > 10)
    });
    Chat {
        shell,
        view,
        of,
        calls,
        cx,
    }
}

impl Chat<'_> {
    pub fn is_there(&mut self, id: impl Into<ElementId>) -> bool {
        let id = id.into();
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    pub fn label(&mut self, id: impl Into<ElementId>) -> String {
        let id = id.into();
        self.cx.update(|window, _| {
            let found = window.try_find(id);
            found
                .and_then(|it| it.label().map(ToOwned::to_owned))
                .unwrap_or_default()
        })
    }

    pub fn click(&mut self, id: impl Into<ElementId>) {
        let id = id.into();
        self.cx.update(|window, cx| window.click(id, cx));
        settle(self.cx);
    }

    pub fn opens_the_feed(&mut self) {
        self.cx.dispatch_action(ShowMcpCalls);
        self.shows(self.calls.len());
    }

    pub fn shows(&mut self, wanted: usize) {
        let (view, all) = (self.view.clone(), self.calls.len());
        wait_until(self.cx, &format!("{wanted} of {all} calls"), |cx| {
            frame(cx);
            view.read_with(cx, |view, _| view.calls_shown()) == Some((wanted, all))
        });
        settle(self.cx);
    }
}

#[gpui_kit::test]
fn the_feed_holds_every_call_of_a_recorded_session(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let all = chat.calls.len();
    let failed = chat.calls.iter().filter(|(_, _, failed)| *failed).count();
    let (first, last) = (chat.calls[0].0, chat.calls[all - 1].0);
    assert!(all > 60 && failed > 5, "{all} calls, {failed} failed");
    assert!(!chat.is_there(ids::timeline_row(first)), "not read yet");
    assert!(!chat.is_there(ids::CHAT_CALLS));

    chat.opens_the_feed();
    for (call, _, _) in chat.calls.clone() {
        assert!(chat.is_there(ids::timeline_row(call)), "{call}");
    }
    let told = chat.label(ids::CHAT_CALLS_COUNT);
    let usta = chat.calls.iter().filter(|(_, it, _)| *it == "usta").count();
    let found = all - failed - usta;
    let lasted = (found * 1_200 + failed * 400 + usta * 200) / 1_000;
    let (minutes, seconds) = (lasted / 60, lasted % 60);
    let wanted = format!("{all} MCP calls · {failed} failed · {minutes}m {seconds:02}s in all");
    assert_eq!(told, wanted);
    let top = bounds(chat.cx, ids::timeline_row(first)).unwrap().origin.y;
    let bottom = bounds(chat.cx, ids::timeline_row(last)).unwrap().origin.y;
    assert!(top < bottom, "the first call stands above the last");
    assert!(
        !chat.is_there(ids::SESSION_TIMELINE),
        "the chat stands aside"
    );
}

#[gpui_kit::test]
fn the_feed_is_narrowed_to_a_server_and_to_what_failed(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    chat.opens_the_feed();
    let of = |server: &str, only_failed: bool, calls: &[(EventId, &'static str, bool)]| {
        let fits = |(_, it, failed): &&(EventId, &'static str, bool)| {
            *it == server && (*failed || !only_failed)
        };
        calls.iter().filter(fits).map(|it| it.0).collect::<Vec<_>>()
    };
    let (usta, failed) = (
        of("usta", false, &chat.calls),
        of("github", true, &chat.calls),
    );
    let found = of("github", false, &chat.calls);

    choose(ids::CHAT_CALLS_SERVER, OF_THE_MENU_USTA, chat.cx);
    chat.shows(usta.len());
    assert!(chat.is_there(ids::timeline_row(usta[0])));
    assert!(!chat.is_there(ids::timeline_row(found[0])));
    assert_eq!(chat.label(ids::CHAT_CALLS_SERVER), "Usta");

    chat.click(ids::CHAT_CALLS_FAILED);
    chat.shows(0);
    let none = chat.label(ids::CHAT_CALLS_NONE);
    assert!(chat.is_there(ids::CHAT_CALLS_NONE), "{none}");

    choose(ids::CHAT_CALLS_SERVER, OF_THE_MENU_ALL, chat.cx);
    chat.shows(failed.len());
    for call in &failed {
        assert!(chat.is_there(ids::timeline_row(*call)));
    }
    assert!(!chat.is_there(ids::timeline_row(found[0])));
    let told = chat.label(ids::CHAT_CALLS_COUNT);
    assert!(
        told.starts_with(&format!("{0} MCP calls · {0} failed", failed.len())),
        "{told}"
    );

    chat.click(ids::CHAT_CALLS_FAILED);
    chat.shows(chat.calls.len());
}

#[gpui_kit::test]
fn a_call_of_the_feed_unfolds_as_its_card_in_the_chat(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let (last, _, _) = chat.calls[chat.calls.len() - 1];
    let in_the_chat = chat.label(ids::timeline_row(last));
    assert!(in_the_chat.starts_with("MCP · "), "{in_the_chat}");
    chat.opens_the_feed();
    assert_eq!(chat.label(ids::timeline_row(last)), in_the_chat);
    let (early, _, _) = chat.calls[0];
    let said = chat.label(ids::timeline_row(early));
    assert_eq!(
        said,
        "MCP · github: search_issues · done · 1.2s GitHub: search issues splits"
    );
    assert!(bounds(chat.cx, ids::call_state(early)).is_some());
    assert!(!chat.is_there(ids::timeline_detail(early)));
    chat.click(ids::timeline_row(early));
    assert!(bounds(chat.cx, ids::timeline_detail(early)).is_some());
    chat.click(ids::timeline_row(early));
    assert!(!chat.is_there(ids::timeline_detail(early)));
}

#[gpui_kit::test]
fn the_keyboard_walks_the_calls_and_unfolds_one(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    chat.opens_the_feed();
    let view = chat.view.clone();
    let stands = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.feed_stop());
    assert_eq!(stands(chat.cx), None, "no ring before a key");
    press(chat.cx, "down");
    settle(chat.cx);
    assert_eq!(stands(chat.cx), Some(chat.calls[0].0), "the first call");
    press(chat.cx, "down");
    settle(chat.cx);
    let here = stands(chat.cx);
    assert_eq!(here, Some(chat.calls[1].0), "the second call by time");
    press(chat.cx, "enter");
    settle(chat.cx);
    assert!(bounds(chat.cx, ids::timeline_detail(chat.calls[1].0)).is_some());
    press(chat.cx, "end");
    settle(chat.cx);
    let last = chat.calls[chat.calls.len() - 1].0;
    assert_eq!(
        view.read_with(chat.cx, |view, _| view.feed_stop()),
        Some(last)
    );
    let row = bounds(chat.cx, ids::timeline_row(last)).unwrap();
    let list = bounds(chat.cx, ids::CHAT_CALLS_LIST).unwrap();
    assert!(
        row.bottom() <= list.bottom() && row.top() >= list.top(),
        "it came into sight"
    );
}

#[gpui_kit::test]
fn the_feed_gives_the_chat_back(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    chat.opens_the_feed();
    press(chat.cx, "escape");
    settle(chat.cx);
    assert!(!chat.is_there(ids::CHAT_CALLS));
    assert!(chat.is_there(ids::SESSION_TIMELINE));

    press(chat.cx, "cmd-f");
    settle(chat.cx);
    chat.click(ids::CHAT_FIND_CALLS);
    chat.shows(chat.calls.len());
    assert!(!chat.is_there(ids::CHAT_FIND), "one bar at a time");
    press(chat.cx, "cmd-f");
    settle(chat.cx);
    assert!(chat.is_there(ids::CHAT_FIND) && !chat.is_there(ids::CHAT_CALLS));
    chat.click(ids::CHAT_FIND_CALLS);
    chat.shows(chat.calls.len());
    chat.click(ids::CHAT_CALLS_CLOSE);
    assert!(!chat.is_there(ids::CHAT_CALLS));
    let view = chat.view.clone();
    assert!(!view.read_with(chat.cx, |view, _| view.is_showing_the_calls()));
    let _ = &chat.shell;
}

#[gpui_kit::test]
fn the_feed_speaks_the_language_of_the_window(cx: &mut TestAppContext) {
    for (tongue, begins, only) in [
        (Tongue::Russian, " вызова MCP · ", "Только ошибки"),
        (Tongue::Kazakh, " MCP шақыру · ", "Тек қателер"),
    ] {
        let _here = here(tongue);
        let mut chat = chat(cx);
        chat.opens_the_feed();
        let told = chat.label(ids::CHAT_CALLS_COUNT);
        assert!(told.contains(begins), "{told}");
        assert_eq!(chat.label(ids::CHAT_CALLS_FAILED), only);
    }
}
