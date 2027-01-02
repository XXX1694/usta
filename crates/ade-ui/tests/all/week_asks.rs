use std::sync::Arc;

use ade_core::week::{Answer, Opened, Week, WeekAsk};
use ade_core::{AgentStatus, BusEvent, TaskSession, time};
use ade_ui::{Shell, ids, prefs};
use chrono::{DateTime, Local, TimeDelta, TimeZone, Utc};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use crate::settings_islands::words_at_the_right_end_on_one_line;
use crate::support::ears::{Ears, begins, ends, part};
use crate::support::kept::{Kept, kept, open};
use crate::support::settings::{click, typed};
use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, frame, session, wait_until};
use crate::week::{
    are_repaired, at_the_chapter, copied, label, noon, settings_that_cannot_be_read,
};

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

fn turns(
    shell: &Entity<Shell>,
    session: &mut TaskSession,
    status: AgentStatus,
    cx: &mut VisualTestContext,
) {
    session.agent_status = status;
    session.touch();
    feed(
        shell,
        cx,
        vec![BusEvent::Session(Arc::new(session.clone()))],
    );
}

fn gives_the_keyboard_to_the_page(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    let page = cockpit(shell, cx).read_with(cx, |cockpit, _| cockpit.page_focus().clone());
    cx.update(|window, cx| window.focus(&page, cx));
    frame(cx);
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
fn the_question_never_comes_while_somebody_waits_for_the_person(cx: &mut TestAppContext) {
    time::hold(noon(28));
    let kept = kept(0);
    at_home_for(30, &kept);
    let (shell, mut coupons, cx) = opened(cx, &kept, AgentStatus::NeedsYou);
    assert!(is_not_asked(&shell, cx), "an agent asks the person");
    turns(&shell, &mut coupons, AgentStatus::Idle, cx);
    comes(&shell, cx);
    for waits in [
        AgentStatus::NeedsYou,
        AgentStatus::GateFailed,
        AgentStatus::Failed,
    ] {
        turns(&shell, &mut coupons, waits, cx);
        assert!(is_not_asked(&shell, cx), "{waits:?} takes the card back");
        turns(&shell, &mut coupons, AgentStatus::ReadyForReview, cx);
        comes(&shell, cx);
    }
}

#[gpui_kit::test]
fn a_card_with_words_stays_when_the_night_comes(cx: &mut TestAppContext) {
    time::hold(at(28, 22, 30));
    let kept = kept(0);
    at_home_for(30, &kept);
    let (shell, _, cx) = opened(cx, &kept, AgentStatus::Idle);
    comes(&shell, cx);
    typed(ids::HOME_IN_THE_WAY_WORDS, WORDS, cx);
    gives_the_keyboard_to_the_page(&shell, cx);
    time::hold(at(28, 23, 30));
    looks_again(&shell, cx);
    assert!(is_asked(cx), "the words are the person's");
    time::hold(at(29, 3, 0));
    looks_again(&shell, cx);
    assert!(is_asked(cx), "in the deep of the night too");
}

#[gpui_kit::test]
fn a_card_stays_while_its_field_holds_the_keyboard_and_leaves_with_it(cx: &mut TestAppContext) {
    time::hold(at(28, 22, 30));
    let kept = kept(0);
    at_home_for(30, &kept);
    let (shell, mut coupons, cx) = opened(cx, &kept, AgentStatus::Idle);
    comes(&shell, cx);
    cx.update(|window, cx| window.click(ids::HOME_IN_THE_WAY_WORDS, cx));
    frame(cx);
    time::hold(at(28, 23, 30));
    looks_again(&shell, cx);
    assert!(
        is_asked(cx),
        "the night does not take it from under the hands"
    );
    turns(&shell, &mut coupons, AgentStatus::Working, cx);
    looks_again(&shell, cx);
    assert!(is_asked(cx), "nor does an agent that begins");
    gives_the_keyboard_to_the_page(&shell, cx);
    assert!(
        is_not_asked(&shell, cx),
        "empty and left alone, it goes as before"
    );
}

#[gpui_kit::test]
fn nothing_is_asked_while_the_settings_cannot_be_read(cx: &mut TestAppContext) {
    time::hold(noon(28));
    let kept = kept(0);
    at_home_for(30, &kept);
    let (shell, _, cx) = opened(cx, &kept, AgentStatus::Idle);
    comes(&shell, cx);
    let (_folder, file) = settings_that_cannot_be_read(cx);
    let asks = cx.update(|_, cx| prefs::current(cx).asks_what_was_in_the_way);
    assert!(asks, "the switch itself stands as usual");
    assert!(
        is_not_asked(&shell, cx),
        "nobody could switch the question off"
    );
    are_repaired(&file, cx);
    comes(&shell, cx);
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
        words: WORDS.into(),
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
    assert!(words_at_the_right_end_on_one_line(cx) > 1);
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
        let kept = kept.first().map(|answer| answer.words.in_the_clear());
        kept == Some(WORDS)
    });
    let this = Week::of(time::now(), &Local);
    let counted = kept.store.opened_by_week().unwrap();
    let voice = counted.iter().find(|one| one.what == Opened::Voice);
    assert_eq!(voice.map(|one| (one.week, one.times)), Some((this, 1)));
}
