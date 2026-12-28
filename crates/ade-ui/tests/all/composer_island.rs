use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, EventBus, EventId, Picks, QuestionAnswer, TaskSession, TextSize,
    TraceEvent, TraceKind, TracePayload,
};
use ade_ui::desk::{self, Behind, StandIn};
use ade_ui::look::{self, ActiveLook as _};
use ade_ui::{Shell, ids, prefs};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    Bounds, ElementId, Entity, Hsla, Pixels, TestAppContext, VisualTestContext, px, size,
};

use crate::support::keys::{bind, press};
use crate::support::pointer::bounds;
use crate::support::wakeups::{let_cards_rest, nudge, pass};
use crate::support::{feed, frame, open, open_session, project, session, trace};
use crate::two_sessions::side_by_side;

const EDGE: f32 = 8.;
const GAP: f32 = 8.;
const GAP_TIGHT: f32 = 4.;
const UNTIL_IT_RESTS: usize = 90;
const AT_REST: usize = 120;
const GROWS_FOR: usize = 60;
const CHECKS: [&str; 3] = ["Lint", "Tests", "Docs"];

struct Desk<'a> {
    shell: Entity<Shell>,
    chat: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn desk(status: AgentStatus, cx: &mut TestAppContext) -> Desk<'_> {
    let bus = EventBus::new(256);
    std::mem::forget(bus.subscribe());
    let (shell, cx) = open(cx, Some(bus));
    cx.update(|_, cx| look::wear(look::usual(), false, cx));
    cx.simulate_resize(size(px(1440.), px(900.)));
    bind(&shell, cx);
    let harbor = project("harbor_app");
    let chat = session(&harbor, "Biometric unlock", status);
    let said = trace(&chat, TraceKind::Message, "The sign-in flow is small.");
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(chat.clone())),
        BusEvent::Trace(Arc::new(said)),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, chat.id);
    pass(UNTIL_IT_RESTS, cx);
    Desk { shell, chat, cx }
}

fn question(of: &TaskSession, several: bool) -> TraceEvent {
    trace(of, TraceKind::Question, "Which checks?").with_payload(TracePayload::Question {
        request_id: "question-1".to_owned(),
        question: "Which checks?".to_owned(),
        options: CHECKS.map(str::to_owned).to_vec(),
        about: Vec::new(),
        several: several.then(Picks::default),
        answer: None,
        settled: None,
    })
}

fn asks(desk: &mut Desk<'_>, several: bool) -> EventId {
    let asked = question(&desk.chat, several);
    let card = asked.id;
    let mut waits = desk.chat.clone();
    waits.agent_status = AgentStatus::NeedsYou;
    let events = vec![
        BusEvent::Session(Arc::new(waits)),
        BusEvent::Trace(Arc::new(asked)),
    ];
    feed(&desk.shell, desk.cx, events);
    card
}

fn asked_event(of: &TaskSession, card: EventId) -> TraceEvent {
    let mut asked = question(of, false);
    asked.id = card;
    asked
}

fn answered(asked: &TraceEvent) -> BusEvent {
    let told = asked.clone().with_payload(TracePayload::Question {
        request_id: "question-1".to_owned(),
        question: "Which checks?".to_owned(),
        options: CHECKS.map(str::to_owned).to_vec(),
        about: Vec::new(),
        several: None,
        answer: Some(QuestionAnswer::Chosen { index: 1 }),
        settled: None,
    });
    BusEvent::Trace(Arc::new(told))
}

fn on_glass(cx: &mut VisualTestContext) {
    cx.update(|_, cx| desk::change(cx, |desk| desk.behind = Behind::Shown(StandIn::Picture)));
    pass(UNTIL_IT_RESTS, cx);
}

fn island(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Bounds<Pixels> {
    let id = id.into();
    bounds(cx, id.clone()).unwrap_or_else(|| panic!("{id:?} is not in the window"))
}

fn laid_in(cx: &mut VisualTestContext, of: Bounds<Pixels>) -> (Vec<Hsla>, Vec<Hsla>) {
    frame(cx);
    cx.update(|window, _| {
        let of = of.scale(window.scale_factor());
        let near = |one: f32, other: f32| (one - other).abs() < 2.;
        let quads = window.painted_quads().into_iter();
        let here = quads.filter(|quad| {
            near(quad.bounds.left().0, of.left().0)
                && near(quad.bounds.top().0, of.top().0)
                && near(quad.bounds.size.width.0, of.size.width.0)
                && near(quad.bounds.size.height.0, of.size.height.0)
        });
        let (mut fills, mut edges) = (Vec::new(), Vec::new());
        for quad in here {
            let fill = quad.background.as_solid().unwrap_or_default();
            if !fill.is_transparent() && !fills.contains(&fill) {
                fills.push(fill);
            }
            let has_an_edge = quad.border_widths.top.0 > 0.;
            if has_an_edge && !edges.contains(&quad.border_color) {
                edges.push(quad.border_color);
            }
        }
        (fills, edges)
    })
}

fn leaves_the_field(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.blur(cx));
    frame(cx);
}

#[gpui_kit::test]
fn the_composer_is_an_island_of_its_own_as_wide_as_the_chat(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::Working, cx);
    on_glass(desk.cx);
    leaves_the_field(desk.cx);
    let centre = island(desk.cx, ids::ISLAND_CENTRE);
    let chat = island(desk.cx, ids::ISLAND_CHAT);
    let field = island(desk.cx, ids::ISLAND_COMPOSER);
    assert_eq!((chat.left(), chat.right()), (centre.left(), centre.right()));
    assert_eq!((field.left(), field.right()), (chat.left(), chat.right()));
    assert_eq!(
        (chat.top(), field.bottom()),
        (centre.top(), centre.bottom())
    );
    assert_eq!(field.top() - chat.bottom(), px(GAP), "a gap of the window");
    let words = island(desk.cx, ids::COMPOSER);
    assert!(field.contains(&words.origin) && field.bottom() >= words.bottom());

    let glass = desk.cx.update(|_, cx| cx.look().glass);
    assert_eq!(
        laid_in(desk.cx, field),
        (vec![glass.chrome], vec![glass.hair]),
        "one fill of chrome glass and one hairline"
    );
    let (fills, _) = laid_in(desk.cx, chat);
    assert_eq!(fills, vec![glass.pane], "the chat is the dense sheet");
    assert!(glass.chrome.a < glass.pane.a);

    desk.cx.simulate_resize(size(px(880.), px(640.)));
    pass(UNTIL_IT_RESTS, desk.cx);
    let chat = island(desk.cx, ids::ISLAND_CHAT);
    let field = island(desk.cx, ids::ISLAND_COMPOSER);
    assert_eq!(field.top() - chat.bottom(), px(GAP_TIGHT));
    assert_eq!((field.left(), field.right()), (chat.left(), chat.right()));
    assert_eq!(chat.left(), px(EDGE));
}

#[gpui_kit::test]
fn the_island_shows_the_keyboard_with_one_hairline_of_the_accent(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::Working, cx);
    on_glass(desk.cx);
    let (glass, ring) = desk.cx.update(|_, cx| (cx.look().glass, cx.theme().ring));
    desk.cx.update(|window, cx| window.click(ids::COMPOSER, cx));
    frame(desk.cx);
    let field = island(desk.cx, ids::ISLAND_COMPOSER);
    assert_eq!(laid_in(desk.cx, field), (vec![glass.chrome], vec![ring]));
    leaves_the_field(desk.cx);
    assert_eq!(
        laid_in(desk.cx, field),
        (vec![glass.chrome], vec![glass.hair])
    );
    assert_ne!(ring, glass.hair);
}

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

fn cx_reduces_motion(cx: &mut VisualTestContext) {
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    frame(cx);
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

#[gpui_kit::test]
fn beside_another_chat_the_island_is_as_wide_as_its_own_chat(cx: &mut TestAppContext) {
    let pair = side_by_side(cx);
    let cx = pair.cx;
    cx.update(|_, cx| look::wear(look::usual(), false, cx));
    on_glass(cx);
    let front = island(cx, ids::CHAT_FRONT);
    let behind = island(cx, ids::CHAT_BESIDE);
    let field = island(cx, ids::ISLAND_COMPOSER);
    let chat = island(cx, ids::ISLAND_CHAT);
    assert_eq!((field.left(), field.right()), (front.left(), front.right()));
    assert_eq!((chat.left(), chat.right()), (front.left(), front.right()));
    assert_eq!(field.top() - chat.bottom(), px(GAP));
    assert_eq!(field.bottom(), front.bottom());
    assert!(
        field.right() <= behind.left() || field.left() >= behind.right(),
        "the island stays under its own chat"
    );
    let glass = cx.update(|_, cx| cx.look().glass);
    frame(cx);
    let dense = cx.update(|window, _| {
        let behind = behind.scale(window.scale_factor());
        let mut quads = window.painted_quads().into_iter();
        quads.any(|quad| {
            let fills = quad.background.as_solid() == Some(glass.pane);
            fills
                && (quad.bounds.left().0 - behind.left().0).abs() < 2.
                && (quad.bounds.size.height.0 - behind.size.height.0).abs() < 2.
        })
    });
    assert!(dense, "the chat behind is a dense sheet down to its foot");
}
