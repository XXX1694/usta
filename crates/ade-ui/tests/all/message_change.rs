use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, EventId, SessionId, TaskSession, TraceEvent, TraceKind, TracePayload,
};
use ade_ui::cockpit::Cockpit;
use ade_ui::{Shell, ids};
use ade_words::editing;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, point, px, size};

use crate::support::agent::{ready, settle, status, write, written};
use crate::support::kept::MENU;
use crate::support::keys::{bind, press};
use crate::support::pointer::{bounds, carry};
use crate::support::{
    agent_screen, feed, frame, open, open_session, trace, use_fake_agent, wait_until, world,
};

const FIRST: &str = "Add the totals to the basket";
const LAST: &str = "Add the sheet of payment";
const ESC: &str = "^[";
const HOUR: f32 = 30.;

fn said(of: &TaskSession, text: &str) -> TraceEvent {
    let payload = TracePayload::Text {
        text: text.to_owned(),
    };
    trace(of, TraceKind::Prompt, text)
        .with_payload(payload)
        .finished()
}

struct Chat<'a> {
    shell: Entity<Shell>,
    first: EventId,
    last: EventId,
    cx: &'a mut VisualTestContext,
}

fn chat(cx: &mut TestAppContext) -> Chat<'_> {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let (_, running, _, mut events) = world();
    let told = [said(&running, FIRST), said(&running, LAST)];
    let [first, last] = [told[0].id, told[1].id];
    events.extend(told.map(|event| BusEvent::Trace(Arc::new(event))));
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    open_session(&shell, cx, running.id);
    settle(cx);
    Chat {
        shell,
        first,
        last,
        cx,
    }
}

fn has(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some())
}

fn changes(message: EventId, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.hover(ids::prompt(message), cx);
        window.render_frame(cx);
        window.click(ids::prompt_change(message), cx);
    });
    settle(cx);
}

fn copied(cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|_, cx| cx.read_from_clipboard()?.text())
}

#[gpui_kit::test]
fn in_a_narrow_column_the_hour_stands_over_the_message(cx: &mut TestAppContext) {
    let chat = chat(cx);
    let (hour, message) = (ids::back_hour(chat.last), ids::prompt(chat.last));
    let both = |cx: &mut VisualTestContext| {
        [hour.clone(), message.clone()].map(|id| bounds(cx, id).unwrap())
    };
    let [at, said] = both(chat.cx);
    assert!(at.right() <= said.left(), "{at:?} beside {said:?}");
    chat.cx.simulate_resize(size(px(880.), px(640.)));
    settle(chat.cx);
    let [at, said] = both(chat.cx);
    assert!(at.bottom() <= said.top(), "{at:?} over {said:?}");
    assert!(at.right() > said.left(), "it begins where the text begins");
    assert!(at.size.width >= px(HOUR), "it is not cut: {at:?}");
}

#[gpui_kit::test]
fn a_sent_message_is_selected_with_the_mouse_and_copied(cx: &mut TestAppContext) {
    let chat = chat(cx);
    let place = bounds(chat.cx, ids::prompt(chat.last)).unwrap();
    let from = place.origin + point(px(1.), px(12.));
    carry(chat.cx, from, from + point(px(420.), px(0.)));
    press(chat.cx, "cmd-c");
    assert_eq!(copied(chat.cx).as_deref(), Some(LAST));

    let menu = |cx: &mut VisualTestContext, item: usize| {
        cx.update(|window, cx| window.right_click(ids::prompt(chat.first), cx));
        frame(cx);
        cx.update(|window, cx| window.within(MENU).click(item, cx));
        settle(cx);
    };
    chat.cx
        .simulate_click(place.origin - point(px(60.), px(0.)), Default::default());
    frame(chat.cx);
    menu(chat.cx, 0);
    assert_eq!(copied(chat.cx).as_deref(), Some(FIRST));
    menu(chat.cx, 2);
    assert_eq!(written(&chat.shell, chat.cx), FIRST);
}

#[gpui_kit::test]
fn the_draft_comes_back_when_the_message_is_left_as_it_was(cx: &mut TestAppContext) {
    let chat = chat(cx);
    write(chat.cx, "half a thought", "");
    changes(chat.first, chat.cx);
    assert_eq!(written(&chat.shell, chat.cx), FIRST);
    assert!(has(ids::COMPOSER_CHANGING_EARLIER, chat.cx), "it is honest");
    changes(chat.last, chat.cx);
    assert_eq!(written(&chat.shell, chat.cx), LAST);
    assert!(!has(ids::COMPOSER_CHANGING_EARLIER, chat.cx));

    write(chat.cx, " again", "escape");
    assert_eq!(written(&chat.shell, chat.cx), "half a thought");
    assert!(!has(ids::COMPOSER_CHANGING, chat.cx));

    changes(chat.last, chat.cx);
    chat.cx
        .update(|window, cx| window.click(ids::COMPOSER_LEAVE_AS_IT_WAS, cx));
    settle(chat.cx);
    assert_eq!(written(&chat.shell, chat.cx), "half a thought");
}

#[gpui_kit::test]
fn the_pencil_is_reached_from_the_keyboard(cx: &mut TestAppContext) {
    let chat = chat(cx);
    press(chat.cx, "cmd-l");
    for _ in 0..12 {
        if crate::support::keys::has_focus(chat.cx, ids::FEED_KEYS) {
            break;
        }
        press(chat.cx, "shift-tab");
    }
    press(chat.cx, "up");
    press(chat.cx, "enter");
    assert_eq!(written(&chat.shell, chat.cx), FIRST);
}

struct Live<'a> {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    id: SessionId,
    _folder: tempfile::TempDir,
    cx: &'a mut VisualTestContext,
}

fn live(cx: &mut TestAppContext) -> Live<'_> {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (cockpit, id) = ready(&shell, folder.path(), cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    Live {
        shell,
        cockpit,
        id,
        _folder: folder,
        cx,
    }
}

impl Live<'_> {
    fn hears(&mut self, text: &str) -> EventId {
        let session = self.cockpit.read_with(self.cx, |cockpit, _| {
            TaskSession::clone(cockpit.state().session(self.id).unwrap())
        });
        let message = said(&session, text);
        let id = message.id;
        feed(
            &self.shell,
            self.cx,
            vec![BusEvent::Trace(Arc::new(message))],
        );
        settle(self.cx);
        id
    }

    fn screen(&mut self) -> String {
        agent_screen(&self.shell, self.id, self.cx)
    }

    fn drain(&mut self) -> String {
        for _ in 0..15 {
            std::thread::sleep(Duration::from_millis(20));
            settle(self.cx);
        }
        self.screen()
    }

    fn waits_for(&mut self, words: &str) {
        let (shell, id) = (self.shell.clone(), self.id);
        wait_until(self.cx, "the words to reach the agent", |cx| {
            settle(cx);
            agent_screen(&shell, id, cx).contains(words)
        });
    }
}

#[gpui_kit::test]
fn the_agent_is_stopped_first_and_the_message_goes_once(cx: &mut TestAppContext) {
    let mut live = live(cx);
    let message = live.hears(LAST);
    status(&live.shell, live.id, AgentStatus::Working, live.cx);
    changes(message, live.cx);
    write(live.cx, " PaymentBottomSheet", "enter");
    press(live.cx, "enter");
    live.waits_for(ESC);
    let told = live.drain();
    assert!(!told.contains("PaymentBottomSheet"), "it is not idle yet");

    status(&live.shell, live.id, AgentStatus::Idle, live.cx);
    live.waits_for("PaymentBottomSheet");
    let told = live.drain();
    assert_eq!(told.matches("PaymentBottomSheet").count(), 1, "{told}");
    assert!(told.find(ESC) < told.find("PaymentBottomSheet"), "{told}");
}

#[gpui_kit::test]
fn a_double_enter_does_not_send_the_draft_that_came_back(cx: &mut TestAppContext) {
    let mut live = live(cx);
    let message = live.hears(LAST);
    write(live.cx, "half a thought", "");
    changes(message, live.cx);
    live.cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input(" PaymentBottomSheet", cx);
        window.press("enter", cx);
        window.press("enter", cx);
    });
    live.waits_for("PaymentBottomSheet");
    let told = live.drain();
    assert_eq!(told.matches("PaymentBottomSheet").count(), 1, "{told}");
    assert!(!told.contains("half a thought"), "{told}");
    assert_eq!(written(&live.shell, live.cx), "half a thought");
}

#[gpui_kit::test]
fn the_empty_field_tells_of_the_arrow_once(cx: &mut TestAppContext) {
    let live = live(cx);
    let placeholder = |cx: &mut VisualTestContext| {
        frame(cx);
        live.shell.read_with(cx, |shell, cx| {
            shell.session().read(cx).placeholder().to_owned()
        })
    };
    let usual = placeholder(live.cx);
    write(live.cx, "round it up", "enter");
    assert_eq!(placeholder(live.cx), editing::up_brings_it_back());
    write(live.cx, "then push", "enter");
    assert_eq!(placeholder(live.cx), usual, "once is enough");
}
