use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, EventBus, EventId, Picks, QuestionAnswer, TaskSession, TraceEvent,
    TraceKind, TracePayload,
};
use ade_ui::desk::{self, Behind, StandIn};
use ade_ui::editor::desk::How;
use ade_ui::look::{self, ActiveLook as _};
use ade_ui::{Shell, ids, prefs};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    Bounds, ElementId, Entity, Hsla, Pixels, TestAppContext, VisualTestContext, px, size,
};

use crate::files_tree::yard;
use crate::support::agent::permission;
use crate::support::keys::bind;
use crate::support::pointer::bounds;
use crate::support::shelf::{Chat, chat};
use crate::support::wakeups::{let_cards_rest, pass};
use crate::support::{cockpit, feed, frame, open, open_session, project, session, trace};
use crate::two_sessions::side_by_side;

pub const EDGE: f32 = 8.;
pub const GAP: f32 = 8.;
const GAP_TIGHT: f32 = 4.;
pub const UNTIL_IT_RESTS: usize = 90;
pub const AT_REST: usize = 120;
pub const GROWS_FOR: usize = 60;
const ROUND: f32 = 14.;
pub const CHECKS: [&str; 3] = ["Lint", "Tests", "Docs"];

pub struct Desk<'a> {
    pub shell: Entity<Shell>,
    pub chat: TaskSession,
    pub cx: &'a mut VisualTestContext,
}

pub fn desk(status: AgentStatus, cx: &mut TestAppContext) -> Desk<'_> {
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

pub fn question(of: &TaskSession, several: bool) -> TraceEvent {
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

pub fn asks(desk: &mut Desk<'_>, several: bool) -> EventId {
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

pub fn asked_event(of: &TaskSession, card: EventId) -> TraceEvent {
    let mut asked = question(of, false);
    asked.id = card;
    asked
}

pub fn answered(asked: &TraceEvent) -> BusEvent {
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

pub fn on_glass(cx: &mut VisualTestContext) {
    cx.update(|_, cx| desk::change(cx, |desk| desk.behind = Behind::Shown(StandIn::Picture)));
    pass(UNTIL_IT_RESTS, cx);
}

pub fn island(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Bounds<Pixels> {
    let id = id.into();
    bounds(cx, id.clone()).unwrap_or_else(|| panic!("{id:?} is not in the window"))
}

pub fn laid_in(cx: &mut VisualTestContext, of: Bounds<Pixels>) -> (Vec<Hsla>, Vec<Hsla>) {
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

pub fn leaves_the_field(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.blur(cx));
    frame(cx);
}

pub fn cx_reduces_motion(cx: &mut VisualTestContext) {
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    frame(cx);
}

fn low_sheets_at_the_foot(cx: &mut VisualTestContext, of: Bounds<Pixels>) -> usize {
    frame(cx);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let of = of.scale(scale);
        let near = |one: f32, other: f32| (one - other).abs() < 2.;
        let quads = window.painted_quads().into_iter();
        let low = quads.filter(|quad| {
            !quad.background.is_transparent()
                && near(quad.bounds.right().0, of.right().0)
                && near(quad.bounds.left().0, of.left().0)
                && near(quad.bounds.bottom().0, of.bottom().0)
                && quad.bounds.size.height.0 < ROUND * 2. * scale
        });
        low.count()
    })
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

#[gpui_kit::test]
fn a_chat_beside_the_code_keeps_the_composer_at_its_foot(cx: &mut TestAppContext) {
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
    yard.cx.update(|window, _| {
        assert!(window.try_find(ids::COMPOSER).is_some());
        assert!(window.try_find(ids::ISLAND_COMPOSER).is_none());
        assert!(window.try_find(ids::ISLAND_CHAT).is_none());
    });
}

fn asks_its_agent(chat: &mut Chat<'_>) -> EventId {
    let cockpit = cockpit(&chat.shell, chat.cx);
    let session = cockpit.read_with(chat.cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(chat.id).unwrap())
    });
    let asked = question(&session, false);
    let card = asked.id;
    feed(&chat.shell, chat.cx, vec![BusEvent::Trace(Arc::new(asked))]);
    let_cards_rest(chat.cx);
    card
}

#[gpui_kit::test]
fn nothing_square_pokes_out_of_the_round_corner_of_the_chat(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    cx_reduces_motion(chat.cx);
    on_glass(chat.cx);
    chat.cx.simulate_resize(size(px(880.), px(640.)));
    pass(UNTIL_IT_RESTS, chat.cx);
    let sheet = island(chat.cx, ids::ISLAND_CHAT);
    assert_eq!(low_sheets_at_the_foot(chat.cx, sheet), 0);
    asks_its_agent(&mut chat);
    let sheet = island(chat.cx, ids::ISLAND_CHAT);
    let feed = island(chat.cx, ids::SESSION_TIMELINE);
    assert_eq!(
        feed.bottom(),
        sheet.bottom(),
        "a short window gives the line of the state away"
    );
    assert_eq!(
        low_sheets_at_the_foot(chat.cx, sheet),
        0,
        "a foot too low for the round corner is not painted"
    );
}

#[gpui_kit::test]
fn a_request_keeps_its_card_in_the_chat_and_the_island_stays_folded(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    cx_reduces_motion(chat.cx);
    let open = island(chat.cx, ids::ISLAND_COMPOSER);
    permission(&chat.shell, chat.id, chat.cx);
    let_cards_rest(chat.cx);
    let asked = cockpit(&chat.shell, chat.cx).read_with(chat.cx, |cockpit, _| {
        let timeline = cockpit.state().timeline(chat.id).unwrap();
        timeline.awaiting_user().unwrap().key()
    });
    let card = island(chat.cx, ids::permission_card(asked));
    let feed = island(chat.cx, ids::SESSION_TIMELINE);
    let field = island(chat.cx, ids::ISLAND_COMPOSER);
    assert!(
        card.top() >= feed.top() && card.bottom() <= feed.bottom(),
        "{card:?} in {feed:?}"
    );
    assert!(
        field.size.height < open.size.height,
        "the tools are put away"
    );
    let words = island(chat.cx, ids::COMPOSER);
    assert!(field.contains(&words.origin) && words.bottom() <= field.bottom());
    let said = chat.shell.read_with(chat.cx, |shell, cx| {
        shell.session().read(cx).placeholder().to_owned()
    });
    assert_eq!(said, "Answer above first");
}
