use ade_core::{AgentStatus, TextSize};
use ade_ui::look::ActiveLook as _;
use ade_ui::{ids, prefs};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Bounds, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::composer_island::{
    AT_REST, CHECKS, EDGE, GAP, GROWS_FOR, UNTIL_IT_RESTS, answered, asked_event, asks,
    cx_reduces_motion, desk, island, laid_in, on_glass,
};
use crate::support::keys::press;
use crate::support::wakeups::{let_cards_rest, nudge, pass};
use crate::support::{feed, frame};

#[gpui_kit::test]
fn an_open_question_stands_on_the_place_of_the_composer(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    let card = asks(&mut desk, false);
    let_cards_rest(desk.cx);
    let (amber, glass) = desk
        .cx
        .update(|_, cx| (cx.theme().warning, cx.look().glass));
    let asked = island(desk.cx, ids::question_card(card));
    let field = island(desk.cx, ids::ISLAND_COMPOSER);
    let chat = island(desk.cx, ids::ISLAND_CHAT);
    let timeline = island(desk.cx, ids::SESSION_TIMELINE);
    let words = island(desk.cx, ids::COMPOSER);
    assert!(
        asked.top() >= field.top() && asked.bottom() <= field.bottom(),
        "{asked:?} in {field:?}"
    );
    assert!(asked.top() >= timeline.bottom(), "it left the feed");
    assert!(
        words.top() >= asked.bottom() && words.bottom() <= field.bottom(),
        "the field stays under the answers"
    );
    assert_eq!(field.top() - chat.bottom(), px(GAP), "the chat gave way");
    let sheet = island(desk.cx, ids::WAITING_CARD);
    assert_eq!(sheet, field, "the warm sheet is the whole island");
    assert_eq!(
        laid_in(desk.cx, sheet),
        (vec![glass.card], vec![amber]),
        "without glass an amber hairline"
    );

    on_glass(desk.cx);
    let glass = desk.cx.update(|_, cx| cx.look().glass);
    let sheet = island(desk.cx, ids::WAITING_CARD);
    assert_eq!(
        laid_in(desk.cx, sheet),
        (vec![glass.card_lit], vec![]),
        "on glass one even warm sheet and no border"
    );

    press(desk.cx, "cmd-shift-a");
    press(desk.cx, "1");
    let is_sent = desk.shell.read_with(desk.cx, |shell, cx| {
        shell.session().read(cx).has_replied(card)
    });
    assert!(is_sent, "a number answers it where it stands now");
    feed(
        &desk.shell,
        desk.cx,
        vec![answered(&asked_event(&desk.chat, card))],
    );
    pass(UNTIL_IT_RESTS, desk.cx);
    desk.cx.update(|window, _| {
        assert!(window.try_find(ids::WAITING_CARD).is_none());
    });
    let field = island(desk.cx, ids::ISLAND_COMPOSER);
    let (fills, _) = laid_in(desk.cx, field);
    assert_eq!(
        fills,
        vec![glass.chrome],
        "the island is the composer again"
    );
}

#[gpui_kit::test]
fn the_answer_goes_back_into_the_feed_as_one_line(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    let card = asks(&mut desk, false);
    let_cards_rest(desk.cx);
    feed(
        &desk.shell,
        desk.cx,
        vec![answered(&asked_event(&desk.chat, card))],
    );
    pass(UNTIL_IT_RESTS, desk.cx);
    let line = island(desk.cx, ids::question_card(card));
    let feed = island(desk.cx, ids::SESSION_TIMELINE);
    let field = island(desk.cx, ids::ISLAND_COMPOSER);
    assert!(
        line.top() >= feed.top() && line.bottom() <= feed.bottom(),
        "{line:?} in {feed:?}"
    );
    assert!(line.bottom() <= field.top());
}

#[gpui_kit::test]
fn the_question_grows_upward_out_of_the_composer_and_then_stands(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, cx);
    let at_rest = island(desk.cx, ids::ISLAND_COMPOSER);
    asks(&mut desk, false);
    let mut before = island(desk.cx, ids::ISLAND_COMPOSER);
    let first = before;
    let mut moved = 0;
    for _ in 0..GROWS_FOR {
        pass(1, desk.cx);
        let now = island(desk.cx, ids::ISLAND_COMPOSER);
        let chat = island(desk.cx, ids::ISLAND_CHAT);
        assert_eq!(now.bottom(), at_rest.bottom(), "its foot stands");
        assert!(now.top() <= before.top(), "it only grows: {now:?}");
        assert_eq!(now.top() - chat.bottom(), px(GAP), "the chat gives way");
        moved += usize::from(now.top() < before.top());
        before = now;
    }
    let grown = before.size.height - at_rest.size.height;
    assert!(grown > px(120.), "the answers have their room: {grown:?}");
    assert!(
        first.size.height < at_rest.size.height + grown / 2.,
        "it began near the composer: {first:?}"
    );
    assert!(moved >= 8, "it grew over many frames: {moved}");
    pass(UNTIL_IT_RESTS, desk.cx);
    assert_eq!(island(desk.cx, ids::ISLAND_COMPOSER), before);
    let asked: usize = (0..AT_REST).map(|_| nudge(desk.cx)).sum();
    assert_eq!(asked, 0, "a question that stands asks for no frames");
}

#[gpui_kit::test]
fn with_reduced_motion_the_question_is_simply_there(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    let at_rest = island(desk.cx, ids::ISLAND_COMPOSER);
    asks(&mut desk, false);
    let first = island(desk.cx, ids::ISLAND_COMPOSER);
    assert!(first.size.height > at_rest.size.height + px(120.));
    for _ in 0..GROWS_FOR {
        pass(1, desk.cx);
        assert_eq!(island(desk.cx, ids::ISLAND_COMPOSER), first);
    }
}

#[gpui_kit::test]
fn several_answers_are_given_in_the_island_too(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    let card = asks(&mut desk, true);
    let_cards_rest(desk.cx);
    press(desk.cx, "cmd-shift-a");
    press(desk.cx, "1");
    press(desk.cx, "3");
    let picks = desk
        .shell
        .read_with(desk.cx, |shell, cx| shell.session().read(cx).picks(card));
    let picks: Vec<usize> = picks.expect("several").indices().collect();
    assert_eq!(picks, [0, 2]);
    let field = island(desk.cx, ids::ISLAND_COMPOSER);
    let reply = island(desk.cx, ids::question_action(card, "reply"));
    assert!(field.contains(&reply.center()), "{reply:?} in {field:?}");
}

#[gpui_kit::test]
fn the_question_keeps_inside_the_smallest_window_with_the_largest_text(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    desk.cx.simulate_resize(size(px(880.), px(640.)));
    desk.cx.update(|_, cx| {
        prefs::change(cx, |prefs| prefs.text_size = TextSize::nearest(130));
    });
    frame(desk.cx);
    let card = asks(&mut desk, false);
    let_cards_rest(desk.cx);
    let field = island(desk.cx, ids::ISLAND_COMPOSER);
    let chat = island(desk.cx, ids::ISLAND_CHAT);
    let centre = island(desk.cx, ids::ISLAND_CENTRE);
    assert!(field.left() >= px(EDGE) && field.right() <= px(880. - EDGE));
    assert_eq!(field.bottom(), centre.bottom());
    assert!(
        chat.top() >= px(EDGE) && chat.size.height > px(0.),
        "{chat:?}"
    );
    for option in 0..CHECKS.len() {
        let row = island(desk.cx, ids::question_option(card, option));
        assert!(
            row.left() >= field.left() && row.right() <= field.right(),
            "{row:?}"
        );
        assert!(row.top() >= field.top() && row.bottom() <= field.bottom());
    }
    let words = island(desk.cx, ids::COMPOSER);
    assert!(words.bottom() <= field.bottom() && words.bottom() <= px(640.));
}

pub fn sheet_that_folds(
    cx: &mut VisualTestContext,
    within: Bounds<Pixels>,
    from: Pixels,
) -> Option<f32> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let (within, from) = (within.scale(scale), from.scale(scale));
        let quads = window.painted_quads().into_iter();
        let folds = quads.filter(|quad| {
            let is_inside = quad.bounds.top() >= from && quad.bounds.bottom() <= within.bottom();
            let is_a_sheet = quad.corner_radii.top_left.0 > 0. && !quad.background.is_transparent();
            is_inside && is_a_sheet && quad.bounds.size.width > within.size.width / 2.
        });
        let tall = folds.map(|quad| quad.bounds.size.height.0 / scale);
        tall.reduce(f32::max)
    })
}

#[gpui_kit::test]
fn the_answered_question_folds_into_the_chat_and_the_composer_is_back_at_once(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(AgentStatus::Working, cx);
    let at_rest = island(desk.cx, ids::ISLAND_COMPOSER);
    let card = asks(&mut desk, false);
    pass(UNTIL_IT_RESTS, desk.cx);
    let grown = island(desk.cx, ids::ISLAND_COMPOSER);
    assert!(grown.size.height > at_rest.size.height + px(120.));
    feed(
        &desk.shell,
        desk.cx,
        vec![answered(&asked_event(&desk.chat, card))],
    );
    assert_eq!(
        island(desk.cx, ids::ISLAND_COMPOSER),
        at_rest,
        "the composer does not wait for the fold"
    );
    let mut before = island(desk.cx, ids::question_card(card)).bottom();
    let mut folding = Vec::new();
    for _ in 0..GROWS_FOR {
        pass(1, desk.cx);
        assert_eq!(island(desk.cx, ids::ISLAND_COMPOSER), at_rest);
        let line = island(desk.cx, ids::question_card(card));
        let timeline = island(desk.cx, ids::SESSION_TIMELINE);
        assert!(
            line.bottom() <= timeline.bottom(),
            "{line:?} in {timeline:?}"
        );
        before = line.bottom();
        folding.extend(sheet_that_folds(desk.cx, timeline, line.top()));
    }
    let first = folding.first().copied().unwrap_or_default();
    let last = folding.last().copied().unwrap_or_default();
    assert!(folding.len() >= 8, "it folds over many frames: {folding:?}");
    assert!(
        first > 120. && last < first / 4.,
        "from the height of the question to a line: {folding:?}"
    );
    assert!(
        folding.windows(2).all(|pair| pair[1] <= pair[0]),
        "it only folds: {folding:?}"
    );
    pass(UNTIL_IT_RESTS, desk.cx);
    assert_eq!(island(desk.cx, ids::question_card(card)).bottom(), before);
    let asked: usize = (0..AT_REST).map(|_| nudge(desk.cx)).sum();
    assert_eq!(asked, 0, "an answered question asks for no frames");
}
