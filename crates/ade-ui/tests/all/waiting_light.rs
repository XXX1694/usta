use std::sync::Arc;

use ade_core::{
    AgentStatus, Asked, AskedKind, BusEvent, EventBus, Glass, SessionId, TaskSession, TraceKind,
    TracePayload, Worn,
};
use ade_ui::desk::{self, Behind, StandIn};
use ade_ui::look::{self, ActiveLook as _};
use ade_ui::session_sign::{Dots, dots_of};
use ade_ui::{Shell, ids, prefs};
use chrono::TimeDelta;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    Background, Bounds, ElementId, Entity, Hsla, Pixels, TestAppContext, VisualTestContext, px,
    size,
};

use crate::support::pointer::bounds;
use crate::support::wakeups::{let_cards_rest, nudge, pass};
use crate::support::{cockpit, feed, frame, open, open_session, project, session, trace};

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
    desk_on(None, waiting, cx)
}

fn desk_on(bus: Option<EventBus>, waiting: AgentStatus, cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, bus);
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

fn worn(desk: &mut Desk<'_>, id: SessionId) -> Option<Worn> {
    let cockpit = cockpit(&desk.shell, desk.cx);
    cockpit.read_with(desk.cx, |cockpit, _| cockpit.state().session(id)?.sign)
}

fn dots(cx: &mut VisualTestContext, id: ElementId, own: Hsla) -> (usize, usize, usize, usize) {
    let sign = island(cx, id);
    frame(cx);
    cx.update(|window, _| {
        let sign = sign.scale(window.scale_factor());
        let quads = window.painted_quads().into_iter();
        let dots = quads.filter(|quad| sign.contains(&quad.bounds.center()));
        let inks: Vec<Background> = dots.map(|quad| quad.background).collect();
        let count = |ink: Hsla| {
            inks.iter()
                .filter(|it| **it == Background::from(ink))
                .count()
        };
        let (lit, unlit) = (count(own), count(own.opacity(0.22)));
        (lit, unlit, inks.len() - lit - unlit, inks.len())
    })
}

#[gpui_kit::test]
fn nothing_is_warm_where_nobody_waits(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::Working, cx);
    on_glass(desk.cx);
    assert!(desk.cx.update(|_, cx| desk::of(cx).shows_through()));
    let (asks, works) = (desk.asks.id, desk.works.id);
    let warm = desk
        .cx
        .update(|_, cx| Background::from(cx.look().glass.card_lit));
    let is_warm = |cx: &mut VisualTestContext| {
        frame(cx);
        cx.update(|window, _| {
            let mut quads = window.painted_quads().into_iter();
            quads.any(|quad| quad.background == warm)
        })
    };
    assert!(
        !is_warm(desk.cx),
        "a working session has no sheet of its own on Home"
    );
    desk.cx.update(|window, _| {
        assert!(window.try_find(ids::lit_on_home(asks)).is_none());
    });
    open_session(&desk.shell, desk.cx, works);
    pass(UNTIL_IT_RESTS, desk.cx);
    assert!(!is_warm(desk.cx), "and none in the session that works");
}

#[gpui_kit::test]
fn what_waits_lies_on_one_even_warm_sheet(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::NeedsYou, cx);
    on_glass(desk.cx);
    let glass = desk.cx.update(|_, cx| cx.look().glass);
    let asked = island(desk.cx, ids::lit_on_home(desk.asks.id));
    let row = island(desk.cx, ids::lit_on_home(desk.waits.id));
    assert!(asked.bottom() <= row.top(), "the islands do not touch");
    for of in [asked, row] {
        let (fills, edges) = laid_in(desk.cx, of);
        assert_eq!(fills, [glass.card_lit], "one fill and nothing under it");
        assert_eq!(edges, [], "no line around a sheet that is warm");
    }
    assert_eq!(glass.card_lit.a, glass.card.a, "as dense as any card");
}

#[gpui_kit::test]
fn without_glass_only_the_open_question_has_an_amber_line(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::NeedsYou, cx);
    let ids = [desk.asks.id, desk.waits.id].map(ids::lit_on_home);
    let lined = |cx: &mut VisualTestContext| {
        let (amber, glass) = cx.update(|_, cx| (cx.theme().warning, cx.look().glass));
        let islands = ids.clone().map(|id| island(cx, id));
        let laid = islands.map(|of| laid_in(cx, of));
        let is_warm = laid.iter().all(|(fills, _)| *fills == [glass.card_lit]);
        let is_plain = laid.iter().all(|(fills, _)| *fills == [glass.card]);
        let edged = laid.map(|(_, edges)| edges == [amber]);
        (is_warm, is_plain, edged)
    };
    let without = (false, true, [true, false]);
    let with = (true, false, [false, false]);
    assert_eq!(lined(desk.cx), without, "nothing behind the window");
    on_glass(desk.cx);
    assert_eq!(lined(desk.cx), with, "glass");
    desk.cx
        .update(|_, cx| desk::change(cx, |desk| desk.eyes.more_contrast = true));
    pass(UNTIL_IT_RESTS, desk.cx);
    assert_eq!(lined(desk.cx), without, "Increase contrast");
    desk.cx.update(|_, cx| {
        desk::change(cx, |desk| {
            desk.eyes.more_contrast = false;
            desk.eyes.less_clear = true;
        })
    });
    pass(UNTIL_IT_RESTS, desk.cx);
    assert_eq!(lined(desk.cx), without, "Reduce transparency");
    desk.cx
        .update(|_, cx| desk::change(cx, |desk| desk.eyes.less_clear = false));
    desk.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.glass = Glass::Off));
    pass(UNTIL_IT_RESTS, desk.cx);
    assert_eq!(lined(desk.cx), without, "the glass switched off");
    desk.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.glass = Glass::Tinted));
    pass(UNTIL_IT_RESTS, desk.cx);
    assert_eq!(lined(desk.cx), with);
    desk.cx.update(|window, _| window.toggle_fullscreen());
    desk.cx.simulate_resize(size(px(1512.), px(982.)));
    pass(UNTIL_IT_RESTS, desk.cx);
    assert_eq!(lined(desk.cx), without, "a full screen");
}

#[gpui_kit::test]
fn a_window_where_something_waits_asks_for_no_frames_at_rest(cx: &mut TestAppContext) {
    let desk = desk(AgentStatus::NeedsYou, cx);
    on_glass(desk.cx);
    island(desk.cx, ids::lit_on_home(desk.waits.id));
    let asked: usize = (0..AT_REST).map(|_| nudge(desk.cx)).sum();
    assert_eq!(asked, 0, "a sheet that stands still is not drawn again");
}

#[gpui_kit::test]
fn the_card_that_waits_in_a_session_is_warm_and_an_answered_one_is_not(cx: &mut TestAppContext) {
    let bus = EventBus::new(64);
    let _replies = bus.subscribe();
    let desk = desk_on(Some(bus), AgentStatus::Working, cx);
    let asked = TracePayload::Permission {
        request_id: "permission-1".to_owned(),
        tool: "Bash".to_owned(),
        detail: "short".to_owned(),
        asked: Some(Asked::new(AskedKind::Command, "flutter pub add local_auth")),
        decision: None,
        settled: None,
    };
    let request = trace(&desk.works, TraceKind::Permission, "Bash").with_payload(asked);
    let card = ids::permission_card(request.id);
    let waits = BusEvent::Trace(Arc::new(request.clone()));
    feed(&desk.shell, desk.cx, vec![waits]);
    open_session(&desk.shell, desk.cx, desk.works.id);
    let_cards_rest(desk.cx);
    let (amber, glass) = desk
        .cx
        .update(|_, cx| (cx.theme().warning, cx.look().glass));
    let of = island(desk.cx, card.clone());
    let (fills, edges) = laid_in(desk.cx, of);
    assert_eq!(
        (fills, edges),
        (vec![glass.card], vec![amber]),
        "without glass"
    );
    on_glass(desk.cx);
    let glass = desk.cx.update(|_, cx| cx.look().glass);
    let of = island(desk.cx, card.clone());
    let (fills, edges) = laid_in(desk.cx, of);
    assert_eq!((fills, edges), (vec![glass.card_lit], vec![]), "on glass");

    desk.cx.update(|window, cx| {
        window.click(ids::permission_action(request.id, "allow"), cx);
    });
    let_cards_rest(desk.cx);
    let of = island(desk.cx, card);
    let (fills, edges) = laid_in(desk.cx, of);
    assert!(
        !fills.contains(&glass.card_lit),
        "an answered card waits no more"
    );
    assert!(!edges.contains(&amber));
    assert!(!fills.is_empty(), "it is a plain card again: {fills:?}");
}

fn begun(desk: &mut Desk<'_>, title: &str, minutes_ago: i64, sign: Option<Worn>) -> SessionId {
    let harbor = project("harbor_app");
    let mut session = session(&harbor, title, AgentStatus::Working);
    session.project_id = desk.works.project_id;
    session.created_at -= TimeDelta::minutes(minutes_ago);
    session.sign = sign;
    feed(&desk.shell, desk.cx, vec![told(&session)]);
    session.id
}

#[gpui_kit::test]
fn living_sessions_get_colours_and_dots_that_differ_and_keep_them(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, cx);
    let living = |desk: &mut Desk<'_>| {
        let cockpit = cockpit(&desk.shell, desk.cx);
        cockpit.read_with(desk.cx, |cockpit, _| {
            let sessions = cockpit.state().sessions().iter();
            sessions
                .filter_map(|session| session.sign)
                .collect::<Vec<Worn>>()
        })
    };
    let first = living(&mut desk);
    assert_eq!(first.len(), 4, "every session that begins gets a sign");
    for at in 0..2 {
        begun(&mut desk, &format!("More {at}"), 0, None);
    }
    let all = living(&mut desk);
    let inks: std::collections::HashSet<u8> = all.iter().map(|worn| worn.ink).collect();
    let shapes: std::collections::HashSet<u8> = all.iter().map(|worn| worn.dots).collect();
    assert_eq!((all.len(), inks.len(), shapes.len()), (6, 6, 6), "{all:?}");
    let asks = desk.asks.id;
    let oldest = worn(&mut desk, asks).unwrap();
    assert_eq!(oldest, Worn { ink: 0, dots: 0 });

    let seventh = begun(&mut desk, "The seventh", 0, None);
    let seventh = worn(&mut desk, seventh).unwrap();
    assert_eq!(
        seventh.ink, oldest.ink,
        "the colour that was taken longest ago"
    );
    assert!(!shapes.contains(&seventh.dots), "and dots nobody wears");

    let mut ended = session(&project("harbor_app"), "Ended long ago", AgentStatus::Done);
    ended.sign = None;
    let old = ended.id;
    feed(&desk.shell, desk.cx, vec![told(&ended)]);
    assert_eq!(
        worn(&mut desk, old),
        None,
        "what has ended is given nothing"
    );
    let kept = Some(Worn { ink: 4, dots: 9 });
    let restored = begun(&mut desk, "After a restart", 600, kept);
    assert_eq!(worn(&mut desk, restored), kept);
    let mut again = TaskSession::clone(&desk.works);
    again.sign = None;
    again.touch();
    let works = desk.works.id;
    let wore = worn(&mut desk, works);
    feed(&desk.shell, desk.cx, vec![told(&again)]);
    assert_eq!(worn(&mut desk, works), wore, "heard again, it stays");

    for (id, wears) in [
        (old, Worn::by_its_id(old)),
        (restored, Worn { ink: 4, dots: 9 }),
    ] {
        let seen = desk.cx.update(|_, cx| dots_of(id, cx));
        assert_eq!(seen, Dots::from(wears), "what a view draws");
    }
}

#[gpui_kit::test]
fn the_same_sessions_wear_the_same_signs_at_every_start(cx: &mut TestAppContext) {
    let mut once = desk(AgentStatus::NeedsYou, cx);
    let ids = [once.asks.id, once.waits.id, once.works.id];
    let worn: Vec<Option<Worn>> = ids.iter().map(|id| worn(&mut once, *id)).collect();
    let written = [0, 1, 2].map(|at| Some(Worn { ink: at, dots: at }));
    assert_eq!(
        worn, written,
        "by the order they begin in, not by their ids"
    );
}

#[gpui_kit::test]
fn a_session_wears_its_own_sign_wherever_it_is_listed(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::NeedsYou, cx);
    let look = look::usual();
    let all = [desk.asks.id, desk.waits.id, desk.works.id];
    for session in all {
        let seen = desk.cx.update(|_, cx| dots_of(session, cx));
        assert_eq!(Some(seen), worn(&mut desk, session).map(Dots::from));
        let (own, shape) = (look.sessions.inks[seen.ink], seen.lit.count_ones() as usize);
        for place in ["sidebar", "home"] {
            let (lit, unlit, other, _) = dots(desk.cx, ids::own_sign(place, session), own);
            let is_whole = lit > 0 && other == 0 && lit * (9 - shape) == unlit * shape;
            assert!(
                is_whole,
                "{place}: {lit} lit, {unlit} unlit, {other} strange"
            );
        }
    }
    let pill = island(desk.cx, ids::waits_on_home(desk.waits.id));
    let word = look.pills.waits;
    let (fills, edges) = laid_in(desk.cx, pill);
    assert_eq!(
        (fills, edges),
        (vec![word.opacity(look.pills.share)], vec![])
    );
    open_session(&desk.shell, desk.cx, desk.works.id);
    pass(UNTIL_IT_RESTS, desk.cx);
    let works = desk.cx.update(|_, cx| dots_of(desk.works.id, cx));
    let own = look.sessions.inks[works.ink];
    let head = dots(desk.cx, ids::SESSION_SIGN.into(), own);
    assert!(head.3 > 0 && head.0 + head.1 < head.3, "it runs: {head:?}");
    desk.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    pass(UNTIL_IT_RESTS, desk.cx);
    let still = dots(desk.cx, ids::SESSION_SIGN.into(), own);
    assert_eq!(still.2, 0, "with reduced motion every dot is lit or unlit");
    assert!(
        desk.cx
            .update(|window, _| window.try_find(ids::SESSION_STATUS).is_none())
    );
    cockpit(&desk.shell, desk.cx).update(desk.cx, |cockpit, cx| cockpit.toggle_sidebar(cx));
    desk.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.status_bar = false));
    pass(UNTIL_IT_RESTS, desk.cx);
    let said = island(desk.cx, ids::SESSION_STATUS);
    let (fills, edges) = laid_in(desk.cx, said);
    assert_eq!(
        (fills, edges),
        (vec![own.opacity(look.pills.share)], vec![])
    );
}
