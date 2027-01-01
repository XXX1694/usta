use std::sync::Arc;

use ade_core::week::{Answer, Opened, Week, WeekAsk};
use ade_core::{AgentStatus, BusEvent, TaskSession, time};
use ade_ui::{Shell, ids, prefs};
use chrono::{DateTime, Local, TimeDelta, TimeZone, Utc};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::ears::{Ears, begins, ends, part};
use crate::support::kept::{Kept, kept, open};
use crate::support::settings::{click, typed};
use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, frame, session, wait_until};
use crate::week::{at_the_chapter, copied, label, noon};

const WORDS: &str = "The panel jumps when I change the tab.";

fn at(day: u32, hour: u32, minute: u32) -> DateTime<Utc> {
    let here = Local.with_ymd_and_hms(2026, 12, day, hour, minute, 0);
    here.unwrap().with_timezone(&Utc)
}

fn is_asked(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.try_find(ids::HOME_IN_THE_WAY).is_some())
}

fn looks_again(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    cockpit(shell, cx).update(cx, |_, cx| cx.notify());
    pass(3, cx);
}

fn is_not_asked(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> bool {
    looks_again(shell, cx);
    !is_asked(cx)
}

fn comes(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    cockpit(shell, cx).update(cx, |_, cx| cx.notify());
    wait_until(cx, "the question of the week", is_asked);
}

fn at_home_for(days: i64, kept: &Kept) {
    let at = time::now() - TimeDelta::days(days);
    kept.store
        .keeps_of_the_week(&WeekAsk::Began { at })
        .unwrap();
}

fn opened<'a>(
    cx: &'a mut TestAppContext,
    kept: &Kept,
    status: AgentStatus,
) -> (Entity<Shell>, TaskSession, &'a mut VisualTestContext) {
    let coupons = session(&kept.project, "Coupons", status);
    let (shell, cx) = open(cx, kept, &[&coupons]);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(1440.), px(900.)));
    wait_until(cx, "the first start to be known", |_| {
        let asked = kept.store.asked_what_was_in_the_way().unwrap();
        asked.began.is_some()
    });
    pass(3, cx);
    (shell, coupons, cx)
}

fn last_asked(kept: &Kept) -> Option<DateTime<Utc>> {
    kept.store.asked_what_was_in_the_way().unwrap().last
}

#[gpui_kit::test]
fn the_question_waits_out_the_first_week_and_then_stands_on_home(cx: &mut TestAppContext) {
    time::hold(noon(14));
    let kept = kept(0);
    let (shell, _, cx) = opened(cx, &kept, AgentStatus::Idle);
    let began = kept.store.asked_what_was_in_the_way().unwrap().began;
    assert_eq!(began, Some(noon(14)), "Usta marks its first start itself");
    assert!(is_not_asked(&shell, cx));
    time::hold(noon(21) - TimeDelta::minutes(1));
    assert!(is_not_asked(&shell, cx), "the week is not over");
    time::hold(noon(21));
    comes(&shell, cx);
    assert_eq!(last_asked(&kept), None, "showing the card keeps nothing");
}

#[gpui_kit::test]
fn the_question_never_comes_while_an_agent_works(cx: &mut TestAppContext) {
    time::hold(noon(28));
    let kept = kept(0);
    at_home_for(30, &kept);
    let (shell, mut coupons, cx) = opened(cx, &kept, AgentStatus::Working);
    assert!(is_not_asked(&shell, cx));
    coupons.agent_status = AgentStatus::ReadyForReview;
    coupons.touch();
    feed(
        &shell,
        cx,
        vec![BusEvent::Session(Arc::new(coupons.clone()))],
    );
    comes(&shell, cx);
    coupons.agent_status = AgentStatus::Working;
    coupons.touch();
    feed(
        &shell,
        cx,
        vec![BusEvent::Session(Arc::new(coupons.clone()))],
    );
    assert!(is_not_asked(&shell, cx), "the card goes when work begins");
    coupons.agent_status = AgentStatus::Idle;
    coupons.touch();
    feed(
        &shell,
        cx,
        vec![BusEvent::Session(Arc::new(coupons.clone()))],
    );
    comes(&shell, cx);
    typed(ids::HOME_IN_THE_WAY_WORDS, WORDS, cx);
    coupons.agent_status = AgentStatus::Working;
    coupons.touch();
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(coupons))]);
    looks_again(&shell, cx);
    assert!(
        is_asked(cx),
        "words that are being written are not taken away"
    );
}

#[gpui_kit::test]
fn the_question_never_comes_at_night(cx: &mut TestAppContext) {
    time::hold(at(27, 23, 30));
    let kept = kept(0);
    at_home_for(30, &kept);
    let (shell, _, cx) = opened(cx, &kept, AgentStatus::Idle);
    assert!(is_not_asked(&shell, cx));
    time::hold(at(28, 3, 0));
    assert!(is_not_asked(&shell, cx));
    time::hold(at(28, 6, 59));
    assert!(is_not_asked(&shell, cx));
    time::hold(at(28, 7, 0));
    comes(&shell, cx);
    time::hold(at(28, 23, 0));
    assert!(is_not_asked(&shell, cx), "the night takes the card back");
}

#[gpui_kit::test]
fn not_now_asks_again_a_week_later(cx: &mut TestAppContext) {
    time::hold(noon(14));
    let kept = kept(0);
    at_home_for(30, &kept);
    let (shell, _, cx) = opened(cx, &kept, AgentStatus::Idle);
    comes(&shell, cx);
    click(ids::HOME_IN_THE_WAY_LATER, cx);
    assert!(is_not_asked(&shell, cx));
    wait_until(cx, "the day of the question to be kept", |_| {
        last_asked(&kept) == Some(noon(14))
    });
    assert!(kept.store.answers_of_the_weeks().unwrap().is_empty());
    time::hold(noon(21) - TimeDelta::minutes(1));
    assert!(is_not_asked(&shell, cx), "once in seven days at most");
    time::hold(noon(21));
    comes(&shell, cx);
}

#[gpui_kit::test]
fn never_again_holds_until_settings_switch_the_question_on(cx: &mut TestAppContext) {
    time::hold(noon(14));
    let kept = kept(0);
    at_home_for(30, &kept);
    let (shell, _, cx) = opened(cx, &kept, AgentStatus::Idle);
    comes(&shell, cx);
    click(ids::HOME_IN_THE_WAY_NEVER, cx);
    assert!(!cx.update(|_, cx| prefs::current(cx).asks_what_was_in_the_way));
    assert!(is_not_asked(&shell, cx));
    time::hold(noon(28));
    assert!(is_not_asked(&shell, cx), "for ever");
    at_the_chapter(&shell, cx);
    click(ids::SETTINGS_ASKS_WEEKLY, cx);
    assert!(cx.update(|_, cx| prefs::current(cx).asks_what_was_in_the_way));
    cx.simulate_resize(size(px(1440.), px(900.)));
    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.show_home(cx));
    comes(&shell, cx);
}

#[gpui_kit::test]
fn an_answer_is_kept_with_its_date_listed_in_settings_and_copied(cx: &mut TestAppContext) {
    time::hold(noon(28));
    let kept = kept(0);
    at_home_for(30, &kept);
    let (shell, _, cx) = opened(cx, &kept, AgentStatus::Idle);
    comes(&shell, cx);
    click(ids::HOME_IN_THE_WAY_SAVE, cx);
    assert!(is_asked(cx), "nothing is kept of an empty field");
    assert_eq!(last_asked(&kept), None);
    typed(ids::HOME_IN_THE_WAY_WORDS, WORDS, cx);
    click(ids::HOME_IN_THE_WAY_SAVE, cx);
    let answer = Answer {
        at: noon(28),
        words: WORDS.to_owned(),
    };
    wait_until(cx, "the answer to be kept", |cx| {
        kept.store.answers_of_the_weeks().unwrap() == [answer.clone()] && !is_asked(cx)
    });
    assert_eq!(last_asked(&kept), Some(noon(28)));
    time::hold(noon(28) + TimeDelta::days(6));
    assert!(
        is_not_asked(&shell, cx),
        "an answer is the question of its week"
    );
    at_the_chapter(&shell, cx);
    let text = format!("Usta: what was in the way\n28 December: {WORDS}");
    wait_until(cx, "the answer on the page", |cx| {
        label(cx, ids::SETTINGS_ANSWERS).as_deref() == Some(text.as_str())
    });
    click(ids::SETTINGS_COPY_ANSWERS, cx);
    assert_eq!(copied(cx), text);
}

#[gpui_kit::test]
fn the_field_of_the_question_hears_a_voice_as_any_plain_field(cx: &mut TestAppContext) {
    time::hold(noon(28));
    let kept = kept(0);
    at_home_for(30, &kept);
    let (shell, _, cx) = opened(cx, &kept, AgentStatus::Idle);
    comes(&shell, cx);
    let ears = Ears::on(cx);
    let mic = part(ids::HOME_IN_THE_WAY_WORDS, ids::COMPOSER_MIC_MARK);
    assert!(cx.update(|window, _| window.try_find(mic).is_some()));
    cx.update(|window, cx| window.click(ids::HOME_IN_THE_WAY_WORDS, cx));
    frame(cx);
    begins(cx);
    ears.say(WORDS, cx);
    ends(cx);
    click(ids::HOME_IN_THE_WAY_SAVE, cx);
    wait_until(cx, "what was said to be kept", |_| {
        let kept = kept.store.answers_of_the_weeks().unwrap();
        kept.first().is_some_and(|answer| answer.words == WORDS)
    });
    let this = Week::of(time::now(), &Local);
    let counted = kept.store.opened_by_week().unwrap();
    let voice = counted.iter().find(|one| one.what == Opened::Voice);
    assert_eq!(voice.map(|one| (one.week, one.times)), Some((this, 1)));
}
