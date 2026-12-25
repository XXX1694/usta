use std::time::Duration;

use ade_core::{AgentStatus, EventId, TraceKind};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::pages::{Chat, chat_that, spoken};
use crate::support::frame;
use crate::support::keys::{bind, press};
use crate::support::wakeups::live_for;

const ANSWERED: Duration = Duration::from_millis(400);
const WORD: &str = "lighthouse";

fn a_long_chat(cx: &mut TestAppContext) -> (Chat, EventId, &mut VisualTestContext) {
    let mut said_first = None;
    let (chat, cx) = chat_that(
        AgentStatus::Done,
        |of| {
            let words = "The lighthouse is painted white".to_owned();
            let said = spoken(of, TraceKind::Message, words);
            said_first = Some(said.id);
            vec![said]
        },
        cx,
    );
    bind(&chat.shell, cx);
    chat.cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
    frame(cx);
    (chat, said_first.unwrap(), cx)
}

fn has_a_palette(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.try_find(ids::PALETTE).is_some())
}

fn opens_what_was_found(cx: &mut VisualTestContext) {
    live_for(ANSWERED, cx);
    press(cx, "enter");
    live_for(ANSWERED, cx);
    assert!(!has_a_palette(cx));
}

fn is_in_sight(event: EventId, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| {
        let page = window.find(ids::SESSION_TIMELINE).bounds();
        let row = window.try_find(ids::timeline_event(event));
        row.is_some_and(|row| {
            let row = row.bounds();
            row.top() >= page.top() && row.bottom() <= page.bottom()
        })
    })
}

#[gpui_kit::test]
fn a_found_word_opens_the_chat_at_its_place_and_escape_leads_back(cx: &mut TestAppContext) {
    let (chat, said, cx) = a_long_chat(cx);
    press(cx, "cmd-k");
    cx.update(|window, cx| window.input(WORD, cx));
    opens_what_was_found(cx);
    let shown = |cx: &mut VisualTestContext| {
        chat.cockpit
            .read_with(cx, |cockpit, _| cockpit.shown_session())
    };
    assert_eq!(shown(cx), Some(chat.session.id));
    assert!(is_in_sight(said, cx), "far above the last page");

    press(cx, "escape");
    assert!(has_a_palette(cx));
    chat.cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
    opens_what_was_found(cx);
    assert_eq!(shown(cx), Some(chat.session.id), "the word is still there");
    assert!(is_in_sight(said, cx));
}

fn grounds_under(event: EventId, cx: &mut VisualTestContext) -> usize {
    cx.update(|window, _| {
        let row = window.find(ids::timeline_event(event)).bounds();
        let middle = row.center().scale(window.scale_factor());
        let painted = window.painted_quads().into_iter();
        let under = painted.filter(|quad| {
            quad.bounds.contains(&middle)
                && quad.content_mask.bounds.contains(&middle)
                && !quad.background.is_transparent()
        });
        under.count()
    })
}

#[gpui_kit::test]
fn the_found_line_is_lit_for_1_2_s_and_then_stands_as_the_others(cx: &mut TestAppContext) {
    let (_chat, said, cx) = a_long_chat(cx);
    press(cx, "cmd-k");
    cx.update(|window, cx| window.input(WORD, cx));
    opens_what_was_found(cx);
    let lit = grounds_under(said, cx);
    live_for(Duration::from_millis(600), cx);
    assert_eq!(grounds_under(said, cx), lit, "still within 1.2 s");
    live_for(Duration::from_millis(500), cx);
    assert_eq!(grounds_under(said, cx), lit - 1);
}

#[gpui_kit::test]
fn whoever_goes_on_in_the_chat_is_not_led_back(cx: &mut TestAppContext) {
    let (_chat, _, cx) = a_long_chat(cx);
    for does in ["x", "enter"] {
        press(cx, "cmd-k");
        cx.update(|window, cx| window.input(WORD, cx));
        opens_what_was_found(cx);
        press(cx, does);
        press(cx, "escape");
        assert!(!has_a_palette(cx), "{does}");
    }
}
