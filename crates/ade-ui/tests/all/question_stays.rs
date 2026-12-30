use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, EventId, Settled, TaskSession, TraceKind, TracePayload};
use ade_ui::editor::desk::How;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ScrollDelta, TestAppContext, VisualTestContext, point, px};

use crate::composer_island::{
    CHECKS, Desk, UNTIL_IT_RESTS, asks, cx_reduces_motion, desk, island, question,
};
use crate::files_tree::yard;
use crate::support::keys::{has_focus, press};
use crate::support::pointer::bounds;
use crate::support::wakeups::{let_cards_rest, pass};
use crate::support::{feed, frame, trace};
use crate::two_sessions::side_by_side;

const NOTES: usize = 80;
const FAR_UP: f32 = 1_500.;

fn waiting(of: &TaskSession) -> BusEvent {
    let mut waits = of.clone();
    waits.agent_status = AgentStatus::NeedsYou;
    BusEvent::Session(Arc::new(waits))
}

fn every_answer_is_there(cx: &mut VisualTestContext, card: EventId) {
    for answer in 0..CHECKS.len() {
        let row = bounds(cx, ids::question_option(card, answer));
        assert!(row.is_some(), "answer {answer} is gone");
    }
}

#[gpui_kit::test]
fn behind_another_chat_a_question_stays_a_card_in_its_feed(cx: &mut TestAppContext) {
    let pair = side_by_side(cx);
    let front = pair.active();
    let (shell, cx) = (pair.shell, pair.cx);
    cx_reduces_motion(cx);
    let (mut ahead, mut behind) = (None, None);
    for (at, of) in [&pair.splits, &pair.table].into_iter().enumerate() {
        let mut asked = question(of, false);
        if let TracePayload::Question { request_id, .. } = &mut asked.payload {
            *request_id = format!("question-{at}");
        }
        match Some(of.id) == front {
            true => ahead = Some(asked.id),
            false => behind = Some(asked.id),
        }
        let events = vec![waiting(of), BusEvent::Trace(Arc::new(asked))];
        feed(&shell, cx, events);
    }
    let (ahead, behind) = (ahead.expect("one is in front"), behind.expect("one behind"));
    let_cards_rest(cx);
    let field = island(cx, ids::ISLAND_COMPOSER);
    let chat_behind = island(cx, ids::CHAT_BESIDE);
    let on_the_island = island(cx, ids::question_card(ahead));
    let in_the_feed = island(cx, ids::question_card(behind));
    assert!(field.contains(&on_the_island.center()));
    assert!(
        chat_behind.contains(&in_the_feed.origin) && in_the_feed.bottom() <= chat_behind.bottom(),
        "{in_the_feed:?} in {chat_behind:?}"
    );
    assert!(!field.contains(&in_the_feed.center()));
    every_answer_is_there(cx, behind);
    every_answer_is_there(cx, ahead);
}

#[gpui_kit::test]
fn beside_the_code_a_question_stays_a_card_in_the_feed(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &["lib/total.dart"]);
    let path = yard.path("lib/total.dart");
    yard.cx.update(|window, cx| {
        yard.page
            .update(cx, |page, cx| page.open(&path, How::ToStay, window, cx));
    });
    yard.presses("cmd-l");
    pass(UNTIL_IT_RESTS, yard.cx);
    let is_aside = yard.shell.read_with(yard.cx, |shell, cx| {
        shell.cockpit().read(cx).shows_the_chat_aside()
    });
    assert!(is_aside, "the chat stands in the panel beside the code");
    cx_reduces_motion(yard.cx);
    let asked = question(&yard.session, false);
    let card = asked.id;
    let events = vec![waiting(&yard.session), BusEvent::Trace(Arc::new(asked))];
    feed(&yard.shell, yard.cx, events);
    let_cards_rest(yard.cx);
    let in_the_feed = island(yard.cx, ids::question_card(card));
    let told = island(yard.cx, ids::SESSION_TIMELINE);
    assert!(
        in_the_feed.top() >= told.top() && in_the_feed.bottom() <= told.bottom(),
        "{in_the_feed:?} in {told:?}"
    );
    every_answer_is_there(yard.cx, card);
    assert!(bounds(yard.cx, ids::ISLAND_COMPOSER).is_none());
}

#[gpui_kit::test]
fn a_question_that_moved_to_the_terminal_stays_a_card_in_the_feed(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    let at_rest = island(desk.cx, ids::ISLAND_COMPOSER);
    let mut asked = question(&desk.chat, false);
    if let TracePayload::Question { settled, .. } = &mut asked.payload {
        *settled = Some(Settled::Elsewhere);
    }
    let card = asked.id;
    let events = vec![waiting(&desk.chat), BusEvent::Trace(Arc::new(asked))];
    feed(&desk.shell, desk.cx, events);
    let_cards_rest(desk.cx);
    let in_the_feed = island(desk.cx, ids::question_card(card));
    let told = island(desk.cx, ids::SESSION_TIMELINE);
    let field = island(desk.cx, ids::ISLAND_COMPOSER);
    assert!(
        in_the_feed.top() >= told.top() && in_the_feed.bottom() <= told.bottom(),
        "{in_the_feed:?} in {told:?}"
    );
    assert!(
        field.size.height <= at_rest.size.height,
        "the island did not grow: {field:?}"
    );
    let stands_below = desk.shell.read_with(desk.cx, |shell, cx| {
        shell.session().read(cx).stands_below(card)
    });
    assert!(!stands_below);
}

fn after_a_long_talk(cx: &mut TestAppContext) -> (Desk<'_>, Vec<EventId>) {
    let desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    let said = |at: usize| trace(&desk.chat, TraceKind::Message, &format!("note {at}")).finished();
    let notes: Vec<_> = (0..NOTES).map(said).collect();
    let keys = notes.iter().map(|note| note.id).collect();
    let events = notes
        .into_iter()
        .map(|note| BusEvent::Trace(Arc::new(note)));
    feed(&desk.shell, desk.cx, events.collect());
    pass(UNTIL_IT_RESTS, desk.cx);
    (desk, keys)
}

fn scrolls_far_up(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let delta = ScrollDelta::Pixels(point(px(0.), px(FAR_UP)));
        window.scroll(ids::SESSION_TIMELINE, delta, cx);
    });
    frame(cx);
    frame(cx);
}

fn notes_in_sight(cx: &mut VisualTestContext, notes: &[EventId]) -> Vec<(usize, f32)> {
    let seen = notes.iter().enumerate().filter_map(|(at, note)| {
        let row = bounds(cx, ids::timeline_event(*note))?;
        Some((at, f32::from(row.top())))
    });
    seen.collect()
}

#[gpui_kit::test]
fn a_question_reaches_its_island_while_the_feed_stands_far_from_its_end(cx: &mut TestAppContext) {
    let (mut desk, notes) = after_a_long_talk(cx);
    scrolls_far_up(desk.cx);
    let before = notes_in_sight(desk.cx, &notes);
    assert!(!before.iter().any(|(at, _)| *at == NOTES - 1), "{before:?}");
    let card = asks(&mut desk, false);
    let_cards_rest(desk.cx);
    let under_the_question = notes_in_sight(desk.cx, &notes);
    assert_eq!(under_the_question.first(), before.first(), "the feed stood");
    assert!(
        under_the_question.iter().all(|note| before.contains(note)),
        "{under_the_question:?} of {before:?}"
    );
    let field = island(desk.cx, ids::ISLAND_COMPOSER);
    for answer in 0..CHECKS.len() {
        let row = island(desk.cx, ids::question_option(card, answer));
        assert!(field.contains(&row.center()), "{row:?} in {field:?}");
    }
    let is_shown = desk.shell.read_with(desk.cx, |shell, cx| {
        shell.session().read(cx).shows_card(card)
    });
    assert!(
        is_shown,
        "a question below counts as seen wherever the feed is"
    );

    press(desk.cx, "cmd-shift-a");
    assert!(has_focus(desk.cx, ids::question_option(card, 0)));
    frame(desk.cx);
    assert_eq!(
        notes_in_sight(desk.cx, &notes),
        under_the_question,
        "the key for what waits does not scroll the feed"
    );
    press(desk.cx, "2");
    let is_sent = desk.shell.read_with(desk.cx, |shell, cx| {
        shell.session().read(cx).has_replied(card)
    });
    assert!(is_sent);
}
