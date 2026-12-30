use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, EventId, Store, TaskSession, TraceEvent, TraceKind};
use ade_ui::cockpit::{CenterView, PanelTab};
use ade_ui::shortcuts::FindInChat;
use ade_ui::{SessionView, Shell, ids};
use chrono::DateTime;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};

use crate::pages::spoken;
use crate::support::keys::{bind, press};
use crate::support::{
    cockpit, command_said, feed, frame, later, open, open_session, project, session, wait_until,
};

const TURNS: usize = 300;
const EARLY: usize = 3;
const FOLDED: usize = 140;

struct Chat<'a> {
    shell: Entity<Shell>,
    view: Entity<SessionView>,
    of: TaskSession,
    asked: EventId,
    ran: EventId,
    cx: &'a mut VisualTestContext,
}

fn turn(of: &TaskSession, number: usize) -> Vec<TraceEvent> {
    let asked = match number {
        EARLY => "where is the Needle".to_owned(),
        _ => format!("task {number}"),
    };
    let output = match number {
        FOLDED => "one line\nthe needle lies here\nand another",
        _ => "nothing new",
    };
    let answer = match number + 1 {
        TURNS => "The **needle** is in `needle.rs`.".to_owned(),
        _ => format!("done {number}"),
    };
    vec![
        spoken(of, TraceKind::Prompt, asked),
        command_said(of, "make", output),
        spoken(of, TraceKind::Message, answer),
    ]
}

fn chat(cx: &mut TestAppContext) -> Chat<'_> {
    let harbor = project("harbor_app");
    let of = session(&harbor, "Biometric unlock", AgentStatus::Idle);
    let known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(of.clone())),
    ];
    let store = Arc::new(Store::open_in_memory().unwrap());
    store.record(&known).unwrap();
    let mut told = Vec::new();
    for number in 0..TURNS {
        told.extend(turn(&of, number));
    }
    let told: Vec<TraceEvent> = told
        .into_iter()
        .enumerate()
        .map(|(second, event)| {
            let at = DateTime::from_timestamp(1_790_000_000 + second as i64, 0).unwrap();
            event.with_timestamps(at, Some(at))
        })
        .collect();
    let (asked, ran) = (told[EARLY * 3].id, told[FOLDED * 3 + 1].id);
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
        asked,
        ran,
        cx,
    }
}

impl Chat<'_> {
    fn shows(&mut self, id: impl Into<ElementId>) -> bool {
        let id = id.into();
        self.cx.update(|window, _| {
            let found = window.try_find(id);
            found.is_some_and(|found| found.visible())
        })
    }

    fn finds(&mut self, words: &str) {
        press(self.cx, "cmd-f");
        self.cx.update(|window, cx| window.input(words, cx));
    }

    fn stands_at(&mut self, at: (usize, usize)) {
        let view = self.view.clone();
        wait_until(self.cx, &format!("the count to be {at:?}"), |cx| {
            later(cx);
            frame(cx);
            view.read_with(cx, |view, _| view.found_count()) == Some(at)
        });
        for _ in 0..4 {
            later(self.cx);
            frame(self.cx);
        }
    }
}

#[gpui_kit::test]
fn a_word_is_walked_through_the_whole_chat_in_a_circle(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let (asked, ran) = (chat.asked, chat.ran);
    assert!(!chat.shows(ids::prompt(asked)), "it is not read yet");
    chat.finds("needle");
    chat.stands_at((3, 4));

    press(chat.cx, "cmd-g");
    chat.stands_at((4, 4));
    press(chat.cx, "cmd-g");
    chat.stands_at((1, 4));
    assert!(chat.shows(ids::prompt(asked)), "an earlier page came");
    press(chat.cx, "enter");
    chat.stands_at((2, 4));
    assert!(
        chat.shows(ids::timeline_detail(ran)),
        "what was folded is open"
    );
    press(chat.cx, "cmd-shift-g");
    chat.stands_at((1, 4));
    press(chat.cx, "cmd-shift-g");
    chat.stands_at((4, 4));

    press(chat.cx, "escape");
    assert!(!chat.shows(ids::CHAT_FIND));
    let cockpit = cockpit(&chat.shell, chat.cx);
    press(chat.cx, "cmd-shift-g");
    let tab = cockpit.read_with(chat.cx, |cockpit, _| cockpit.panel_tab());
    assert_eq!(
        tab,
        PanelTab::Changes,
        "the key is that of the changes again"
    );
}

#[gpui_kit::test]
fn what_is_said_meanwhile_is_counted_and_the_place_stays(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    chat.finds("needle");
    chat.stands_at((3, 4));
    let said = spoken(&chat.of, TraceKind::Message, "one more needle".to_owned());
    let (shell, told) = (chat.shell.clone(), BusEvent::Trace(Arc::new(said)));
    feed(&shell, chat.cx, vec![told]);
    chat.stands_at((3, 5));

    press(chat.cx, "cmd-f");
    chat.cx
        .update(|window, cx| window.input("no such words", cx));
    chat.stands_at((0, 0));
    assert!(chat.shows(ids::CHAT_FIND_COUNT));
}

#[gpui_kit::test]
fn on_the_page_of_the_code_the_key_is_not_that_of_the_chat(cx: &mut TestAppContext) {
    let chat = chat(cx);
    let cockpit = cockpit(&chat.shell, chat.cx);
    cockpit.update(chat.cx, |cockpit, cx| cockpit.show_code(cx));
    frame(chat.cx);
    let shown = cockpit.read_with(chat.cx, |cockpit, _| cockpit.view());
    assert_eq!(shown, CenterView::Code);
    chat.cx.update(|window, cx| window.blur(cx));
    frame(chat.cx);
    chat.cx.dispatch_action(FindInChat);
    frame(chat.cx);
    let is_finding = chat.view.read_with(chat.cx, |view, _| view.is_finding());
    assert!(!is_finding);
}
