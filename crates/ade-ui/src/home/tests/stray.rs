use std::sync::Arc;

use ade_core::week::WeekAsk;
use ade_core::{AgentStatus, Store, TaskSession, time};
use chrono::{Local, TimeDelta, TimeZone as _, Utc};
use gpui_kit::TestAppContext;

use super::{Desk, RESTED, TICK, chosen, desk, question, told};
use crate::ids;
use crate::tokens::motion;

const HOME_COMES_IN: usize = 8;
const FAR_TOO_LATE: usize = 200;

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
    fn writes_in_the_chat_of(&mut self, session: &TaskSession) {
        let id = session.id;
        let cockpit = self.shell.read_with(self.cx, |it, _| it.cockpit().clone());
        cockpit.update(self.cx, |cockpit, cx| cockpit.open_session(id, cx));
        self.pass(RESTED);
        let page = cockpit.read_with(self.cx, |cockpit, _| cockpit.page_focus().clone());
        let is_in_a_field = self
            .cx
            .update(|window, cx| window.focused(cx).is_some() && !page.is_focused(window));
        assert!(is_in_a_field, "the chat gives the keyboard to its composer");
    }

    fn frames_until_a_number_answers(&mut self) -> usize {
        let mut frames = 0;
        while frames < FAR_TOO_LATE {
            self.press("2");
            frames += 1;
            if let Some(reply) = self.told() {
                assert!(chosen(Some(reply)).is_some(), "the number answered");
                return frames;
            }
        }
        frames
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
    desk.pass(RESTED);
    let answers = store.answers_of_the_weeks().unwrap();
    let written = answers.iter().map(|it| it.words.in_the_clear());
    let written: Vec<&str> = written.collect();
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
fn home_reached_from_a_chat_answers_a_number_as_soon_as_the_question_has_stood(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(cx);
    let port = desk.session("Choose a port", AgentStatus::NeedsYou);
    let rests = desk.session("Coupons", AgentStatus::Idle);
    desk.hears(vec![told(&port), question(&port), told(&rests)]);
    desk.pass(RESTED);
    desk.writes_in_the_chat_of(&rests);
    let cockpit = desk.shell.read_with(desk.cx, |it, _| it.cockpit().clone());
    cockpit.update(desk.cx, |cockpit, cx| cockpit.show_home(cx));
    let stands = motion::REST.as_millis().div_ceil(TICK.as_millis());
    let stands = usize::try_from(stands).unwrap() + HOME_COMES_IN;
    let frames = desk.frames_until_a_number_answers();
    assert!(
        frames <= stands,
        "{frames} frames until a number answered, a question stands after {stands}"
    );
}
