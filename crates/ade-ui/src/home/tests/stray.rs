use std::sync::Arc;

use ade_core::week::WeekAsk;
use ade_core::{AgentStatus, Store, time};
use chrono::{Local, TimeDelta, TimeZone as _, Utc};
use gpui_kit::TestAppContext;

use super::{Desk, RESTED, chosen, desk, question, told};
use crate::{ids, prefs};

const HANDS_GO_ON: usize = 30;
const HANDS_ARE_STILL: usize = 130;

fn asked_at_noon(cx: &mut TestAppContext) -> (Desk<'_>, Arc<Store>) {
    let noon = Local.with_ymd_and_hms(2026, 12, 28, 12, 0, 0).unwrap();
    time::hold(noon.with_timezone(&Utc));
    let mut desk = desk(cx);
    let rests = desk.session("Coupons", AgentStatus::Idle);
    desk.hears(vec![told(&rests)]);
    let store = Arc::new(Store::open_in_memory().unwrap());
    let at = time::now() - TimeDelta::days(30);
    store.keeps_of_the_week(&WeekAsk::Began { at }).unwrap();
    let cockpit = desk.shell.read_with(desk.cx, |it, _| it.cockpit().clone());
    let kept = Arc::clone(&store);
    cockpit.update(desk.cx, |cockpit, cx| cockpit.use_store(kept, cx));
    desk.pass(RESTED);
    assert!(
        desk.sees(ids::HOME_IN_THE_WAY),
        "nobody works, nobody waits and it is noon"
    );
    (desk, store)
}

impl Desk<'_> {
    fn looks_again(&mut self) {
        let cockpit = self.shell.read_with(self.cx, |it, _| it.cockpit().clone());
        cockpit.update(self.cx, |_, cx| cx.notify());
        self.pass(1);
    }
}

#[gpui_kit::test]
fn the_card_of_the_week_stays_under_the_hands_and_its_number_answers_nobody(
    cx: &mut TestAppContext,
) {
    let (mut desk, store) = asked_at_noon(cx);
    desk.click(ids::HOME_IN_THE_WAY_WORDS);
    let port = desk.session("Choose a port", AgentStatus::NeedsYou);
    let works = desk.session("Totals", AgentStatus::Working);
    desk.hears(vec![told(&port), question(&port), told(&works)]);
    desk.pass(RESTED);
    desk.press("2");
    assert_eq!(desk.told(), None, "the number belongs to the field");
    assert!(
        desk.sees(ids::HOME_IN_THE_WAY),
        "the card stays while its field holds the keyboard"
    );
    desk.click(ids::HOME_IN_THE_WAY_SAVE);
    desk.pass(HANDS_ARE_STILL);
    let answers = store.answers_of_the_weeks().unwrap();
    let written: Vec<&str> = answers.iter().map(|it| it.words.as_str()).collect();
    assert_eq!(written, ["2"]);
    assert!(!desk.sees(ids::HOME_IN_THE_WAY), "it was answered");
    let cockpit = desk.shell.read_with(desk.cx, |it, _| it.cockpit().clone());
    let page = cockpit.read_with(desk.cx, |cockpit, _| cockpit.page_focus().clone());
    desk.cx.update(|window, cx| window.focus(&page, cx));
    desk.press("2");
    assert_eq!(
        chosen(desk.told()),
        Some((port.id, 1)),
        "outside of it as ever"
    );
}

#[gpui_kit::test]
fn a_number_typed_right_after_its_field_left_answers_nobody(cx: &mut TestAppContext) {
    let (mut desk, _store) = asked_at_noon(cx);
    desk.click(ids::HOME_IN_THE_WAY_WORDS);
    let port = desk.session("Choose a port", AgentStatus::NeedsYou);
    desk.hears(vec![told(&port), question(&port)]);
    desk.pass(RESTED);
    desk.cx.update(|_, cx| {
        prefs::change(cx, |prefs| prefs.asks_what_was_in_the_way = false);
    });
    desk.looks_again();
    assert!(
        !desk.sees(ids::HOME_IN_THE_WAY),
        "the question was switched off under the hands"
    );
    desk.press("2");
    assert_eq!(desk.told(), None, "it was typed for the field that left");
    for key in ["a", "shift-b"] {
        desk.pass(HANDS_GO_ON);
        desk.press(key);
        assert_eq!(desk.told(), None, "{key}");
    }
    for again in 1..=3 {
        desk.pass(HANDS_GO_ON);
        desk.press("2");
        assert_eq!(desk.told(), None, "the hands wrote a moment ago: {again}");
    }
    desk.pass(HANDS_GO_ON);
    desk.press("2");
    assert_eq!(
        chosen(desk.told()),
        Some((port.id, 1)),
        "two seconds after the last letter, whatever numbers were pressed meanwhile"
    );
}

#[gpui_kit::test]
fn a_number_answers_as_ever_once_the_hands_were_still(cx: &mut TestAppContext) {
    let (mut desk, _store) = asked_at_noon(cx);
    desk.click(ids::HOME_IN_THE_WAY_WORDS);
    let port = desk.session("Choose a port", AgentStatus::NeedsYou);
    desk.hears(vec![told(&port), question(&port)]);
    desk.pass(RESTED);
    desk.cx.update(|_, cx| {
        prefs::change(cx, |prefs| prefs.asks_what_was_in_the_way = false);
    });
    desk.looks_again();
    desk.pass(HANDS_ARE_STILL);
    desk.press("2");
    assert_eq!(chosen(desk.told()), Some((port.id, 1)));
}
