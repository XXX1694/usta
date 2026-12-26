use ade_core::strangers::Strangers;
use ade_project::knowledge::{LONGEST_RULE, kept_of};
use gpui_kit::AppContext as _;

use super::*;
use crate::support::keys::{ALL_OF_IT, bind, press};

const SAID: [&str; 2] = ["не трогай сгенерированные", "ты правил cart.g.dart"];
const EDITED: &str = "Перед правкой запускать генератор";

impl Desk<'_> {
    fn is_offered(&mut self) -> EventId {
        self.says(FIRST);
        self.says(SECOND);
        let key = self.offers(RULE, &SAID).unwrap();
        self.waits(key, is_open);
        key
    }

    fn types(&mut self, words: &str) {
        self.click(ids::RULE_TEXT);
        press(self.cx, ALL_OF_IT);
        self.cx.update(|window, cx| window.input(words, cx));
        frame(self.cx);
    }

    fn refused(&self) -> Vec<String> {
        refused_rules(&self.home(), &self.project.id.to_string())
    }

    fn after_a_restart(&mut self) -> RuleStands {
        let event = self.heard.last().unwrap().clone();
        let known = vec![
            BusRecv::Event(BusEvent::Project(Arc::new(self.project.clone()))),
            BusRecv::Event(BusEvent::Session(Arc::new(self.session.clone()))),
        ];
        let (home, key) = (self.home(), event.id);
        let cockpit = self.cx.update(|_, cx| {
            cx.new(|cx| {
                let mut cockpit = Cockpit::new(None, None, cx);
                cockpit.use_home(home, cx);
                cockpit.receive(known, cx);
                cockpit.hears_an_offer(&event, cx);
                cockpit
            })
        });
        let stands = |cx: &mut VisualTestContext| {
            cockpit.read_with(cx, |cockpit, _| {
                cockpit.rule_card(key).map(|card| card.stands.clone())
            })
        };
        wait_until(self.cx, "the offer to be looked at again", |cx| {
            stands(cx).is_some_and(|stands| stands != RuleStands::Looking)
        });
        stands(self.cx).unwrap()
    }
}

#[gpui_kit::test]
fn a_long_rule_is_refused_in_words_and_never_cut(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let long = format!("{}кроме миграций", "не трогай эти файлы ".repeat(25));
    assert!(long.chars().count() > LONGEST_RULE);
    let message = desk.says(&long);
    desk.begins(message);
    desk.waits(message, is_open);
    desk.click(ids::RULE_SAVE);
    assert!(desk.sees(ids::RULE_FAILED));
    assert!(desk.sees(ids::RULE_TEXT), "the words stay in the form");
    assert!(desk.rules().is_empty());

    desk.types(EDITED);
    assert!(!desk.sees(ids::RULE_FAILED));
    desk.click(ids::RULE_SAVE);
    desk.waits(message, is_kept);
    let text = fs::read_to_string(&desk.rules()[0]).unwrap();
    assert_eq!(text, format!("{EDITED}\n"));
}

#[gpui_kit::test]
fn escape_closes_the_form_and_answers_nothing(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    bind(&desk.shell, desk.cx);
    let key = desk.is_offered();
    desk.click(ids::RULE_EDIT);
    desk.types(EDITED);
    press(desk.cx, "escape");
    later(desk.cx);
    frame(desk.cx);
    assert!(!desk.sees(ids::RULE_TEXT));
    assert!(desk.sees(ids::rule_card(key)), "the offer still waits");
    assert!(desk.stands(key).is_some_and(|stands| is_open(&stands)));
    assert!(desk.refused().is_empty());

    desk.click(ids::RULE_EDIT);
    desk.click(ids::RULE_SAVE);
    desk.waits(key, is_kept);
    let text = fs::read_to_string(&desk.rules()[0]).unwrap();
    assert!(text.contains(EDITED), "the edit was not lost: {text}");
}

#[gpui_kit::test]
fn a_no_after_an_edit_is_a_no_to_the_words_of_the_agent(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    fs::write(
        desk.project.root.join("CLAUDE.md"),
        "Always run `make fmt`.\n",
    )
    .unwrap();
    let key = desk.is_offered();
    desk.click(ids::RULE_EDIT);
    desk.types("Never run `make fmt`.");
    desk.click(ids::RULE_SAVE);
    desk.waits(key, |stands| {
        matches!(stands, RuleStands::Open(Meets::Against(_)))
    });
    desk.click(ids::RULE_NO);
    desk.waits(key, |stands| *stands == RuleStands::Gone);
    let (home, project) = (desk.home(), desk.project.id.to_string());
    wait_until(desk.cx, "the no to be kept", |_| {
        refused_rules(&home, &project) == [RULE]
    });
}

#[gpui_kit::test]
fn an_offer_saved_in_other_words_is_not_asked_again(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let key = desk.is_offered();
    desk.click(ids::RULE_EDIT);
    desk.types(EDITED);
    desk.click(ids::RULE_SAVE);
    let RuleStands::Kept(file) = desk.waits(key, is_kept) else {
        panic!("it is not saved");
    };
    let project = desk.project.id.to_string();
    let known = kept_of(&desk.home(), &project, &key.to_string());
    assert_eq!(known.as_ref(), Some(&file));
    assert_eq!(desk.after_a_restart(), RuleStands::Kept(file.clone()));
    fs::remove_file(&file).unwrap();
    assert_eq!(desk.after_a_restart(), RuleStands::Gone);
}

#[gpui_kit::test]
fn a_message_of_one_quote_opens_the_form_too(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let message = desk.says("> Keep out of the build folder");
    desk.begins(message);
    desk.waits(message, is_open);
    assert!(desk.sees(ids::RULE_TEXT));
    desk.click(ids::RULE_SAVE);
    desk.waits(message, is_kept);
    let text = fs::read_to_string(&desk.rules()[0]).unwrap();
    assert_eq!(text, "Keep out of the build folder\n");

    let log = format!("```\n{}```", "error: it broke\n".repeat(40));
    let message = desk.says(&log);
    desk.begins(message);
    desk.waits(message, is_open);
    desk.click(ids::RULE_SAVE);
    assert!(desk.sees(ids::RULE_FAILED), "a rule needs words");
    assert_eq!(desk.rules().len(), 1);
}

#[gpui_kit::test]
fn an_offer_tells_of_the_words_of_strangers(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.is_offered();
    assert!(!desk.sees(ids::RULE_STRANGERS));
    let mut session = desk.session.clone();
    session.strangers = Some(Strangers::person("mallory"));
    let read = vec![BusEvent::Session(Arc::new(session))];
    feed(&desk.shell, desk.cx, read);
    assert!(desk.sees(ids::RULE_STRANGERS));
}
