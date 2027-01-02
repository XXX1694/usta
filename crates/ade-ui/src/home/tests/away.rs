use ade_core::{AgentStatus, LAYOUT_FILE, Layout, SessionId, TaskSession, time};
use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::base::test_support::texts;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::*;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Context, ElementId, Entity, Hsla, Pixels, TestAppContext, Window, div};

use super::{Desk, RESTED, TICK, desk, edited, told};
use crate::cockpit::Cockpit;
use crate::home::row::ink_of;
use crate::tokens::motion::WORDS_COME;
use crate::{ids, layout_memory};

impl Desk<'_> {
    fn cockpit(&mut self) -> Entity<Cockpit> {
        self.shell
            .read_with(self.cx, |shell, _| shell.cockpit().clone())
    }

    pub(super) fn is_away(&mut self, from: DateTime<Utc>, for_minutes: i64) {
        time::hold(from);
        self.cockpit().update(self.cx, |cockpit, cx| {
            cockpit.leaves(cx);
        });
        time::hold(from + TimeDelta::minutes(for_minutes));
    }

    pub(super) fn comes_back(&mut self) {
        self.cockpit()
            .update(self.cx, |cockpit, cx| cockpit.comes_back(cx));
        self.pass(RESTED);
    }

    fn opens_and_leaves(&mut self, session: &TaskSession) {
        let id = session.id;
        self.cockpit()
            .update(self.cx, |cockpit, cx| cockpit.open_session(id, cx));
        self.pass(RESTED);
        self.cockpit()
            .update(self.cx, |cockpit, cx| cockpit.show_home(cx));
        self.pass(RESTED);
    }

    pub(super) fn top_of(&mut self, id: impl Into<ElementId>) -> Pixels {
        let id = id.into();
        self.cx.update(|window, _| window.find(id).bounds().top())
    }
}

fn rested(desk: &Desk<'_>, title: &str, status: AgentStatus, at: DateTime<Utc>) -> TaskSession {
    let mut session = desk.session(title, status);
    session.diff.files = 1;
    session.rested_at = Some(at);
    session
}

#[gpui_kit::test]
fn what_ended_while_nobody_looked_stands_apart_until_it_is_seen(cx: &mut TestAppContext) {
    let start = time::now();
    let mut desk = desk(cx);
    let at = |minutes| start + TimeDelta::minutes(minutes);
    let works = desk.session("Write the test", AgentStatus::Working);
    let before = rested(&desk, "Old news", AgentStatus::ReadyForReview, at(-5));
    let ready = rested(&desk, "Rate limits", AgentStatus::ReadyForReview, at(20));
    let second = rested(
        &desk,
        "Widget timeline",
        AgentStatus::ReadyForReview,
        at(25),
    );
    let failed = rested(&desk, "Currency picker", AgentStatus::GateFailed, at(30));
    desk.is_away(start, 200);
    let sessions = [&works, &before, &ready, &second, &failed];
    let known = sessions.map(told).into_iter();
    let edits = [&before, &ready, &second, &failed].map(edited);
    desk.hears(known.chain(edits).collect());
    desk.comes_back();

    let away = ids::home_section("away");
    assert!(desk.sees(away.clone()));
    assert!(desk.sees(ids::HOME_AWAY_MORE));
    let order = [
        desk.top_of(ids::home_section("review")),
        desk.top_of(ids::home_card(before.id)),
        desk.top_of(away.clone()),
        desk.top_of(ids::home_card(ready.id)),
    ];
    assert!(
        order.is_sorted(),
        "what ended meanwhile follows under Ready: {order:?}"
    );
    let heads = ["working", "review"].map(|lane| desk.top_of(ids::home_section(lane)));
    assert_eq!(heads[0], heads[1], "the lanes stand side by side");
    let left_of = |desk: &mut Desk<'_>, id: ElementId| {
        desk.cx.update(|window, _| window.find(id).bounds().left())
    };
    let fell = left_of(&mut desk, ids::home_card(failed.id));
    let at_work = left_of(&mut desk, ids::home_section("working"));
    assert!(fell < at_work, "what fell meanwhile needs the person");
    let needs = ids::home_section("needs-you");
    let count = desk.cx.update(|window, _| {
        let drawn = texts(window);
        let own = drawn.iter().filter(|text| text.path().contains(&needs));
        own.map(|text| text.text().to_owned()).collect::<Vec<_>>()
    });
    assert_eq!(count, ["1"], "the capsule counts as the sentence does");
    assert!(desk.sees(ids::home_review(ready.id)));
    assert!(desk.sees(ids::home_answer(failed.id)));
    let sentence = desk.sentence();
    let news = "One needs you. While you were away two got ready, one failed. One working.";
    assert_eq!(sentence, news);

    desk.opens_and_leaves(&ready);
    let of_the_review = desk.top_of(ids::home_section("review"));
    assert!(desk.sees(away.clone()), "one is not seen yet");
    assert!(desk.top_of(ids::home_card(ready.id)) > of_the_review);

    let left = [second.id, failed.id];
    desk.cockpit()
        .update(desk.cx, |cockpit, cx| cockpit.sees(&left, cx));
    desk.pass(RESTED);
    assert!(desk.sees(away.clone()), "it does not leave under the hand");
    assert!(!desk.sees(ids::HOME_AWAY_MORE), "everything is seen");
    desk.opens_and_leaves(&works);
    assert!(!desk.sees(away));
}

#[gpui_kit::test]
fn a_short_absence_is_no_absence(cx: &mut TestAppContext) {
    let start = time::now();
    let mut desk = desk(cx);
    let at = start + TimeDelta::minutes(5);
    let ready = rested(&desk, "Rate limits", AgentStatus::ReadyForReview, at);
    desk.is_away(start, 9);
    desk.hears(vec![told(&ready), edited(&ready)]);
    desk.comes_back();
    assert!(!desk.sees(ids::home_section("away")));
    assert!(desk.sees(ids::home_section("review")));
}

#[gpui_kit::test]
fn what_ended_while_usta_was_closed_is_told_by_the_next_start(
    cx: &mut TestAppContext,
    next: &mut TestAppContext,
) {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join(LAYOUT_FILE);
    let closed = time::now();
    time::hold(closed);
    cx.executor().allow_parking();
    let kept = file.clone();
    cx.update(|cx| layout_memory::install(Some(kept), Layout::default(), cx));
    cx.quit();
    let left = Layout::load(&file);
    assert_eq!(left.left_at, Some(closed.timestamp_millis()));

    time::hold(closed + TimeDelta::minutes(200));
    next.update(|cx| layout_memory::install(None, left, cx));
    let mut desk = desk(next);
    let ended = closed + TimeDelta::minutes(20);
    let ready = rested(&desk, "Rate limits", AgentStatus::ReadyForReview, ended);
    desk.hears(vec![told(&ready), edited(&ready)]);
    desk.pass(RESTED);
    assert!(desk.sees(ids::home_section("away")));
    let left_at = desk.cx.update(|_, cx| layout_memory::current(cx).left_at);
    assert_eq!(left_at, None, "it is told once");
}

struct Named {
    of: SessionId,
    is_seen: bool,
    ink: Option<Hsla>,
}

impl Render for Named {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.ink = Some(ink_of(self.of, self.is_seen, window, cx));
        div()
    }
}

#[gpui_kit::test]
fn a_name_that_was_seen_goes_quiet_in_170_ms(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (name, cx) = cx.add_window_view(|_, _| Named {
        of: SessionId::new(),
        is_seen: false,
        ink: None,
    });
    let (bright, quiet) = cx.update(|_, cx| (cx.theme().foreground, cx.theme().muted_foreground));
    assert_eq!(name.read_with(cx, |name, _| name.ink), Some(bright));
    name.update(cx, |name, cx| {
        name.is_seen = true;
        cx.notify();
    });
    let mut inks = Vec::new();
    for _ in 0..12 {
        cx.update(|window, cx| window.render_frame(cx));
        inks.push(name.read_with(cx, |name, _| name.ink).unwrap());
        cx.executor().advance_clock(TICK);
        name.update(cx, |_, cx| cx.notify());
    }
    let is = |ink: Hsla, like: Hsla| (ink.l - like.l).abs() < 1e-5;
    let took = inks.iter().position(|ink| is(*ink, quiet)).unwrap();
    let frames = WORDS_COME.as_millis().div_ceil(TICK.as_millis());
    assert!(is(inks[0], bright), "{inks:?}");
    assert_eq!(took as u128, frames, "{inks:?}");
    let left = |ink: Hsla| (ink.l - quiet.l).abs();
    let goes_down = inks.windows(2).all(|two| left(two[1]) <= left(two[0]));
    assert!(goes_down, "it only grows quieter: {inks:?}");
}

#[gpui_kit::test]
fn when_only_what_fell_ended_meanwhile_the_absence_still_has_its_capsule(cx: &mut TestAppContext) {
    let start = time::now();
    let mut desk = desk(cx);
    let works = desk.session("Write the test", AgentStatus::Working);
    let at = start + TimeDelta::minutes(30);
    let failed = rested(&desk, "Currency picker", AgentStatus::GateFailed, at);
    desk.is_away(start, 200);
    let known = [&works, &failed].map(told).into_iter();
    desk.hears(known.chain([edited(&failed)]).collect());
    desk.comes_back();
    assert!(desk.sees(ids::home_card(failed.id)), "it lies in Needs you");
    assert!(
        desk.sees(ids::home_section("away")),
        "the absence is named, with how long it was"
    );
    assert!(desk.sees(ids::HOME_AWAY_MORE), "and can be marked as seen");
}

#[gpui_kit::test]
fn a_narrow_window_tells_the_absence_above_its_lanes(cx: &mut TestAppContext) {
    let start = time::now();
    let mut desk = desk(cx);
    let works = desk.session("Write the test", AgentStatus::Working);
    let asks = desk.session("Choose a port", AgentStatus::NeedsYou);
    let at = start + TimeDelta::minutes(20);
    let ready = rested(&desk, "Rate limits", AgentStatus::ReadyForReview, at);
    desk.is_away(start, 200);
    let known = [&works, &asks, &ready].map(told).into_iter();
    desk.hears(known.chain([edited(&ready)]).collect());
    desk.comes_back();
    let away = ids::home_section("away");
    let lane = ids::home_lane("needs-you");
    let wide = [desk.top_of(lane.clone()), desk.top_of(away.clone())];
    assert_eq!(
        wide[0], wide[1],
        "with nothing else ready it heads the lane of a wide window"
    );

    desk.cx
        .simulate_resize(gpui_kit::size(gpui_kit::px(880.), gpui_kit::px(678.)));
    desk.pass(RESTED);
    let narrow = [
        desk.top_of(away),
        desk.top_of(ids::home_card(ready.id)),
        desk.top_of(lane),
    ];
    assert!(
        narrow.is_sorted_by(|one, next| one < next),
        "as the ladder of the morning does: {narrow:?}"
    );
    let low = desk.cx.update(|window, _| window.viewport_size().height);
    assert!(narrow[1] < low, "and what got ready is in sight");
}
