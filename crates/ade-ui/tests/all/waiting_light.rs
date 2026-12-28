use std::sync::Arc;

use ade_core::{
    AgentStatus, Asked, AskedKind, BusEvent, Glass, SessionId, TaskSession, TraceKind, TracePayload,
};
use ade_ui::desk::{self, Behind, StandIn};
use ade_ui::look::{self, ActiveLook as _};
use ade_ui::session_sign::dots_of;
use ade_ui::{Shell, ids, prefs};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    Background, Bounds, ElementId, Entity, Hsla, Pixels, TestAppContext, VisualTestContext, px,
    size,
};

use crate::support::pointer::bounds;
use crate::support::wakeups::{let_cards_rest, nudge, pass};
use crate::support::{cockpit, feed, frame, open, open_session, project, session, trace};

const SIDE: f32 = 44.;
const FOOT: f32 = 40.;
const UNTIL_IT_RESTS: usize = 90;
const AT_REST: usize = 120;

struct Desk<'a> {
    shell: Entity<Shell>,
    asks: TaskSession,
    waits: TaskSession,
    works: TaskSession,
    cx: &'a mut VisualTestContext,
}

fn told(session: &TaskSession) -> BusEvent {
    BusEvent::Session(Arc::new(session.clone()))
}

fn desk(waiting: AgentStatus, cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    cx.update(|_, cx| look::wear(look::usual(), false, cx));
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let asks = session(&harbor, "Biometric unlock", waiting);
    let waits = session(&harbor, "Invoice table", waiting);
    let works = session(&harbor, "Uneven splits", AgentStatus::Working);
    let ready = session(&harbor, "Rate limit", AgentStatus::ReadyForReview);
    let all = [&asks, &waits, &works, &ready].map(told);
    let events = [BusEvent::Project(Arc::new(harbor))].into_iter().chain(all);
    feed(&shell, cx, events.collect());
    pass(UNTIL_IT_RESTS, cx);
    Desk {
        shell,
        asks,
        waits,
        works,
        cx,
    }
}

fn on_glass(cx: &mut VisualTestContext) {
    cx.update(|_, cx| desk::change(cx, |desk| desk.behind = Behind::Shown(StandIn::Picture)));
    pass(UNTIL_IT_RESTS, cx);
}

fn lamps(cx: &mut VisualTestContext) -> Vec<Bounds<Pixels>> {
    cx.update(|window, _| {
        let lamps = window.find_all(ids::LAMP).into_iter();
        lamps.map(|lamp| lamp.bounds()).collect()
    })
}

fn island(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Bounds<Pixels> {
    let id = id.into();
    bounds(cx, id.clone()).unwrap_or_else(|| panic!("{id:?} is not in the window"))
}

fn lies_in(lamp: Bounds<Pixels>, island: Bounds<Pixels>) -> bool {
    lamp.left() > island.left()
        && lamp.right() < island.right()
        && lamp.top() > island.top()
        && lamp.bottom() < island.bottom()
}

fn painted_in(
    cx: &mut VisualTestContext,
    of: Bounds<Pixels>,
    has: impl Fn(Hsla, Hsla) -> bool,
) -> bool {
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
        let wanted = here.filter(|quad| {
            let fill = quad.background.as_solid().unwrap_or_default();
            let edge = match quad.border_widths.top.0 > 0. {
                true => quad.border_color,
                false => Hsla::default(),
            };
            has(fill, edge)
        });
        wanted.count() > 0
    })
}

#[gpui_kit::test]
fn nothing_glows_where_nobody_waits(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::Working, cx);
    on_glass(desk.cx);
    assert!(desk.cx.update(|_, cx| desk::of(cx).shows_through()));
    assert_eq!(lamps(desk.cx), [], "working sessions have no light on Home");
    open_session(&desk.shell, desk.cx, desk.works.id);
    pass(UNTIL_IT_RESTS, desk.cx);
    assert_eq!(lamps(desk.cx), [], "and none in the session that works");
    let id = desk.asks.id;
    desk.cx.update(|window, _| {
        assert!(window.try_find(ids::lit_on_home(id)).is_none());
    });
}

#[gpui_kit::test]
fn one_light_lies_under_each_island_that_waits_and_inside_it(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::NeedsYou, cx);
    assert_eq!(
        lamps(desk.cx),
        [],
        "a window with nothing behind it has no glass"
    );
    on_glass(desk.cx);
    let glass = desk.cx.update(|_, cx| cx.look().glass);
    let lit = lamps(desk.cx);
    assert_eq!(lit.len(), 2, "two wait, two lights: {lit:?}");
    let asked = island(desk.cx, ids::lit_on_home(desk.asks.id));
    let row = island(desk.cx, ids::lit_on_home(desk.waits.id));
    assert!(asked.bottom() <= row.top(), "the islands do not touch");
    for of in [asked, row] {
        let own: Vec<_> = lit.iter().filter(|lamp| lies_in(**lamp, of)).collect();
        assert_eq!(own.len(), 1, "one light in {of:?}: {lit:?}");
        let has_a_sheet = painted_in(desk.cx, of, |fill, _| fill == glass.card_lit);
        assert!(has_a_sheet, "the glass of the island lies over its light");
        let amber = desk.cx.update(|_, cx| cx.theme().warning);
        let has_an_edge = painted_in(desk.cx, of, |_, edge| edge == amber);
        assert!(!has_an_edge, "a light or a border, never both");
    }
    let high = lit.iter().find(|lamp| lies_in(**lamp, asked)).unwrap();
    assert_eq!(high.left() - asked.left(), px(SIDE));
    assert_eq!(asked.right() - high.right(), px(SIDE));
    assert_eq!(asked.bottom() - high.bottom(), px(FOOT));
    let low = lit.iter().find(|lamp| lies_in(**lamp, row)).unwrap();
    let share = row.size.height / px(143.);
    assert!(share < 1., "a row is a low island: {row:?}");
    assert!((low.left() - row.left() - px(SIDE * share)).abs() < px(0.5));
    assert!((row.bottom() - low.bottom() - px(FOOT * share)).abs() < px(0.5));
    assert!(glass.card_lit.a < 1.0 && glass.lamp.a == 1.0);
}

#[gpui_kit::test]
fn without_glass_what_waits_has_an_amber_hairline_and_no_light(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::NeedsYou, cx);
    let ids = [desk.asks.id, desk.waits.id].map(ids::lit_on_home);
    let edged = |cx: &mut VisualTestContext| {
        let amber = cx.update(|_, cx| cx.theme().warning);
        let islands = ids.clone().map(|id| island(cx, id));
        let edged = islands.map(|of| painted_in(cx, of, |_, edge| edge == amber));
        (lamps(cx).len(), edged)
    };
    assert_eq!(
        edged(desk.cx),
        (0, [true, true]),
        "nothing behind the window"
    );
    on_glass(desk.cx);
    assert_eq!(edged(desk.cx), (2, [false, false]), "glass");
    desk.cx
        .update(|_, cx| desk::change(cx, |desk| desk.eyes.more_contrast = true));
    pass(UNTIL_IT_RESTS, desk.cx);
    assert_eq!(edged(desk.cx), (0, [true, true]), "Increase contrast");
    desk.cx.update(|_, cx| {
        desk::change(cx, |desk| {
            desk.eyes.more_contrast = false;
            desk.eyes.less_clear = true;
        })
    });
    pass(UNTIL_IT_RESTS, desk.cx);
    assert_eq!(edged(desk.cx), (0, [true, true]), "Reduce transparency");
    desk.cx
        .update(|_, cx| desk::change(cx, |desk| desk.eyes.less_clear = false));
    desk.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.glass = Glass::Off));
    pass(UNTIL_IT_RESTS, desk.cx);
    assert_eq!(edged(desk.cx), (0, [true, true]), "the glass switched off");
    desk.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.glass = Glass::Tinted));
    pass(UNTIL_IT_RESTS, desk.cx);
    assert_eq!(edged(desk.cx), (2, [false, false]));
    desk.cx.update(|window, _| window.toggle_fullscreen());
    desk.cx.simulate_resize(size(px(1512.), px(982.)));
    pass(UNTIL_IT_RESTS, desk.cx);
    assert_eq!(edged(desk.cx), (0, [true, true]), "a full screen");
}

#[gpui_kit::test]
fn a_lit_window_at_rest_asks_for_no_frames(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::NeedsYou, cx);
    on_glass(desk.cx);
    assert_eq!(lamps(desk.cx).len(), 2);
    let asked: usize = (0..AT_REST).map(|_| nudge(desk.cx)).sum();
    assert_eq!(asked, 0, "a light that stands still is not drawn again");
}

#[gpui_kit::test]
fn the_card_that_waits_in_a_session_has_the_one_light_of_its_screen(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::Working, cx);
    let asked = Asked::new(AskedKind::Command, "flutter pub add local_auth");
    let request =
        trace(&desk.works, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
            request_id: "permission-1".to_owned(),
            tool: "Bash".to_owned(),
            detail: "short".to_owned(),
            asked: Some(asked),
            decision: None,
            settled: None,
        });
    let card = ids::permission_card(request.id);
    feed(
        &desk.shell,
        desk.cx,
        vec![BusEvent::Trace(Arc::new(request))],
    );
    open_session(&desk.shell, desk.cx, desk.works.id);
    let_cards_rest(desk.cx);
    let amber = desk.cx.update(|_, cx| cx.theme().warning);
    let of = island(desk.cx, card.clone());
    assert_eq!(lamps(desk.cx), []);
    assert!(painted_in(desk.cx, of, |_, edge| edge == amber));
    on_glass(desk.cx);
    let of = island(desk.cx, card);
    let lit = lamps(desk.cx);
    assert_eq!(lit.len(), 1, "one card waits: {lit:?}");
    assert!(lies_in(lit[0], of), "{:?} in {of:?}", lit[0]);
    assert_eq!(lit[0].left() - of.left(), px(SIDE));
    assert_eq!(of.bottom() - lit[0].bottom(), px(FOOT));
    assert!(!painted_in(desk.cx, of, |_, edge| edge == amber));
}

#[gpui_kit::test]
fn a_session_wears_its_own_sign_wherever_it_is_listed(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::NeedsYou, cx);
    let look = look::usual();
    let all = [desk.asks.id, desk.waits.id, desk.works.id];
    let painted = |cx: &mut VisualTestContext, id: ElementId, session: SessionId| {
        let sign = island(cx, id);
        let ink = look.sessions.inks[dots_of(session).ink];
        frame(cx);
        cx.update(|window, _| {
            let sign = sign.scale(window.scale_factor());
            let quads = window.painted_quads().into_iter();
            let dots = quads.filter(|quad| sign.contains(&quad.bounds.center()));
            let inks: Vec<Background> = dots.map(|quad| quad.background).collect();
            let lit = inks.iter().filter(|it| **it == Background::from(ink));
            let unlit = Background::from(ink.opacity(0.22));
            let unlit = inks.iter().filter(|it| **it == unlit);
            (lit.count(), unlit.count(), inks.len())
        })
    };
    let nine = |(lit, unlit, all): (usize, usize, usize), session: SessionId| {
        let shape = dots_of(session).lit.count_ones() as usize;
        lit + unlit == all && lit > 0 && lit * (9 - shape) == unlit * shape
    };
    for session in all {
        for place in ["sidebar", "home"] {
            let dots = painted(desk.cx, ids::own_sign(place, session), session);
            assert!(nine(dots, session), "{place}: {dots:?}");
        }
    }
    let waits = ids::waits_on_home(desk.waits.id);
    let pill = island(desk.cx, waits);
    let word = look.pills.waits;
    let is_flat = painted_in(desk.cx, pill, |fill, edge| {
        fill == word.opacity(look.pills.share) && edge == Hsla::default()
    });
    assert!(is_flat, "the pill is one flat fill");
    open_session(&desk.shell, desk.cx, desk.works.id);
    pass(UNTIL_IT_RESTS, desk.cx);
    let dots = painted(desk.cx, ids::SESSION_SIGN.into(), desk.works.id);
    assert!(dots.0 > 0, "the head of the session wears it too: {dots:?}");
    assert!(
        desk.cx
            .update(|window, _| window.try_find(ids::SESSION_STATUS).is_none())
    );
    cockpit(&desk.shell, desk.cx).update(desk.cx, |cockpit, cx| cockpit.toggle_sidebar(cx));
    desk.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.status_bar = false));
    pass(UNTIL_IT_RESTS, desk.cx);
    let said = island(desk.cx, ids::SESSION_STATUS);
    let own = look.sessions.inks[dots_of(desk.works.id).ink];
    let is_own = painted_in(desk.cx, said, |fill, _| {
        fill == own.opacity(look.pills.share)
    });
    assert!(is_own, "a working session says so in its own colour");
    frame(desk.cx);
}
