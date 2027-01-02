use ade_core::{AgentStatus, BusEvent, Notice, Outcome, QueueStep, TextSize, time};
use chrono::TimeDelta;
use gpui_kit::base::test_support::texts;
use gpui_kit::{ElementId, TestAppContext, px, size as sized};

use super::night::Slept;
use super::{Desk, RESTED, desk, question, request, told, two_who_wait};
use crate::cockpit::HomeKey;
use crate::{ids, text_size};

const SECRET: &str = "credentials.json";

impl Desk<'_> {
    fn all_words_in(&mut self, place: impl Into<ElementId>) -> Vec<String> {
        let place = place.into();
        self.cx.update(|window, _| {
            let drawn = texts(window);
            let own = drawn.iter().filter(|text| text.path().contains(&place));
            own.map(|text| text.text().to_owned()).collect()
        })
    }
}

#[gpui_kit::test]
fn who_waits_says_how_long_once_and_has_one_amber_sign_however_many_wait(cx: &mut TestAppContext) {
    let (mut desk, mut port, mut install) = two_who_wait(cx);
    let mut third = desk.session("Rename it", AgentStatus::NeedsYou);
    for session in [&mut port, &mut install, &mut third] {
        session.updated_at = time::now() - TimeDelta::minutes(7);
    }
    let rest = vec![
        told(&port),
        question(&port),
        told(&install),
        request(&install),
    ];
    for more in [rest, vec![told(&third), request(&third)]] {
        desk.hears(more);
        desk.pass(RESTED);
        let words = desk.all_words_in(ids::home_card(install.id));
        let times = words.iter().filter(|said| said.contains("7m"));
        assert_eq!(times.count(), 1, "{words:?}");
        assert!(desk.sees(ids::waits_on_home(install.id)));
        assert!(!desk.sees(ids::flag("home", install.id)), "the pill is it");
    }
}

fn a_night_with_a_secret(desk: &mut Desk<'_>, file: &str) -> Slept {
    let mut night = Slept::after(9);
    let done = (QueueStep::Done, Outcome::NotProven);
    let mut events = vec![night.ended(desk, "First", done, &[(5, 70)])];
    let mut second = night.ended(desk, "Second", done, &[(80, 200)]);
    if let BusEvent::QueueMorning(morning) = &mut second {
        let files = vec![format!("api/{file}")];
        std::sync::Arc::make_mut(morning).notices = vec![Notice::PrivateFiles(files)];
    }
    events.push(second);
    events.extend(night.tasks());
    let from = night.began;
    desk.sleeps_and_returns(from, events);
    night
}

#[gpui_kit::test]
fn a_secret_in_a_commit_is_told_whole_at_any_width_and_any_size_of_text(cx: &mut TestAppContext) {
    time::hold(time::now());
    let mut desk = desk(cx);
    let night = a_night_with_a_secret(&mut desk, SECRET);
    let told = ids::queue_over(night.tasks[1].id);
    for percent in [100, 130] {
        desk.cx
            .update(|_, cx| text_size::follow(TextSize::nearest(percent), cx));
        for width in [880., 1000., 1440., 1920.] {
            desk.cx.simulate_resize(sized(px(width), px(700.)));
            desk.pass(RESTED);
            let words = desk.all_words_in(told.clone());
            let whole = format!("{SECRET} in a commit");
            assert!(words.contains(&whole), "{percent} % at {width}: {words:?}");
        }
    }
    desk.cx
        .update(|_, cx| text_size::follow(TextSize::default(), cx));
}

#[gpui_kit::test]
fn a_file_with_an_endless_name_keeps_the_warning_about_it(cx: &mut TestAppContext) {
    time::hold(time::now());
    let mut desk = desk(cx);
    desk.cx.simulate_resize(sized(px(880.), px(700.)));
    let file = format!("{}.pem", "the-key-of-the-shop-".repeat(12));
    let night = a_night_with_a_secret(&mut desk, &file);
    let words = desk.all_words_in(ids::queue_over(night.tasks[1].id));
    let warns = |said: &String| said.contains('…') && said.ends_with(".pem in a commit");
    assert!(words.iter().any(warns), "{words:?}");
    assert!(desk.sees(ids::home_section(HomeKey::Away.name())));
}
