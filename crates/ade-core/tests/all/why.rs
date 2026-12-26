use std::path::Path;
use std::sync::Arc;

use ade_core::why::{Facts, facts_of_a_turn, facts_of_an_edit, text_of};
use ade_core::{GateStatus, SessionId, Stage, Tone, TraceEvent, TraceKind, TracePayload};
use chrono::TimeDelta;

struct Talk {
    session: SessionId,
    events: Vec<Arc<TraceEvent>>,
}

impl Talk {
    fn new() -> Self {
        Self {
            session: SessionId::new(),
            events: Vec::new(),
        }
    }

    fn tells(&mut self, kind: TraceKind, by: Option<&str>, payload: TracePayload) -> usize {
        let mut event = TraceEvent::new(self.session, Stage::Direct, "claude", kind, "row");
        event.payload = payload;
        event.agent_id = by.map(str::to_owned);
        event.started_at += TimeDelta::seconds(self.events.len() as i64);
        event.finished_at = Some(event.started_at);
        self.events.push(Arc::new(event));
        self.events.len() - 1
    }

    fn says(&mut self, kind: TraceKind, by: Option<&str>, text: &str) -> usize {
        let text = text.to_owned();
        self.tells(kind, by, TracePayload::Text { text })
    }

    fn edits(&mut self, by: Option<&str>) -> usize {
        let edit = TracePayload::FileEdit {
            path: "/work/cart.rs".to_owned(),
            added: 1,
            removed: 0,
            diff: "@@ -0,0 +1 @@\n+one".to_owned(),
        };
        self.tells(TraceKind::FileEdit, by, edit)
    }

    fn checks(&mut self, passed: bool) -> usize {
        let status = match passed {
            true => GateStatus::Passed,
            false => GateStatus::Failed,
        };
        let check = TracePayload::Gate {
            check: "tests".to_owned(),
            command: "cargo test".to_owned(),
            status,
            output: String::new(),
            ended: None,
        };
        self.tells(TraceKind::GateCheck, None, check)
    }

    fn facts(&self, edit: usize) -> Facts {
        facts_of_an_edit(&self.events, self.events[edit].id, Path::new("/work"))
    }
}

fn words(event: Option<&Arc<TraceEvent>>) -> Option<&str> {
    event.map(|event| text_of(event))
}

#[test]
fn an_edit_leads_to_the_message_the_words_before_it_and_the_checks_after_it() {
    let mut talk = Talk::new();
    talk.says(TraceKind::Prompt, None, "Add coupons");
    talk.says(TraceKind::Message, None, "I begin with the cart.");
    let first = talk.edits(None);
    talk.says(TraceKind::Message, None, "Now the total.");
    let second = talk.edits(None);
    let red = talk.checks(false);
    talk.says(TraceKind::Prompt, None, "Show the total");
    let third = talk.edits(None);
    let green = talk.checks(true);

    let facts = talk.facts(first);
    assert_eq!(words(facts.asked.as_ref()), Some("Add coupons"));
    assert_eq!(words(facts.said.as_ref()), Some("I begin with the cart."));
    assert_eq!(facts.evidence.unwrap().tone, Tone::Failed);
    assert_eq!(facts.checked, Some(talk.events[red].id));
    assert!(!facts.is_later);
    let facts = talk.facts(second);
    assert_eq!(words(facts.said.as_ref()), Some("Now the total."));
    let facts = talk.facts(third);
    assert_eq!(words(facts.asked.as_ref()), Some("Show the total"));
    assert_eq!(facts.said, None, "nothing was said in this turn");
    assert_eq!(facts.checked, Some(talk.events[green].id));
}

#[test]
fn a_check_of_a_later_turn_is_found_and_said_to_be_later() {
    let mut talk = Talk::new();
    talk.says(TraceKind::Prompt, None, "Add coupons");
    let edit = talk.edits(None);
    talk.says(TraceKind::Prompt, None, "What is in the cart?");
    talk.says(TraceKind::Message, None, "Two lines.");
    talk.says(TraceKind::Prompt, None, "Run the tests");
    let green = talk.checks(true);
    talk.says(TraceKind::Prompt, None, "Once more");
    talk.checks(false);
    let facts = talk.facts(edit);
    assert_eq!(words(facts.asked.as_ref()), Some("Add coupons"));
    assert_eq!(facts.checked, Some(talk.events[green].id));
    assert!(facts.is_later && facts.evidence.is_some());
}

#[test]
fn a_command_that_checks_nothing_is_no_check() {
    let mut talk = Talk::new();
    talk.says(TraceKind::Prompt, None, "Add coupons");
    let edit = talk.edits(None);
    let looks = TracePayload::Command {
        command: "ls src".to_owned(),
        exit_code: Some(0),
        output: String::new(),
    };
    talk.tells(TraceKind::Command, None, looks);
    let facts = talk.facts(edit);
    assert_eq!((facts.checked, facts.evidence), (None, None));
    assert!(!facts.is_later);
    let red = talk.checks(false);
    let writes = TracePayload::Command {
        command: "sed -i '' 's/a/b/' cart.rs".to_owned(),
        exit_code: Some(0),
        output: String::new(),
    };
    talk.tells(TraceKind::Command, None, writes);
    let facts = talk.facts(edit);
    assert_eq!(facts.checked, Some(talk.events[red].id));
}

#[test]
fn of_a_change_at_an_unknown_moment_only_a_check_at_the_end_or_later_counts() {
    let mut talk = Talk::new();
    let asked = talk.says(TraceKind::Prompt, None, "Format it");
    let tests = TracePayload::Command {
        command: "cargo test".to_owned(),
        exit_code: Some(0),
        output: String::new(),
    };
    talk.tells(TraceKind::Command, None, tests);
    let of_the_turn =
        |talk: &Talk| facts_of_a_turn(&talk.events, talk.events[asked].id, Path::new("/work"));
    assert_eq!(of_the_turn(&talk).checked, None, "maybe it ran before");
    let end = talk.checks(true);
    let facts = of_the_turn(&talk);
    assert_eq!(facts.checked, Some(talk.events[end].id));
    assert!(facts.evidence.is_some());
}

#[test]
fn an_edit_of_a_helper_belongs_to_the_message_that_sent_it() {
    let mut talk = Talk::new();
    talk.says(TraceKind::Prompt, None, "Add coupons");
    talk.says(TraceKind::Message, Some("a1"), "I look at the cart.");
    talk.says(TraceKind::Prompt, None, "What is the time?");
    talk.says(TraceKind::Message, None, "Five.");
    let late = talk.edits(Some("a1"));
    let facts = talk.facts(late);
    assert_eq!(words(facts.asked.as_ref()), Some("Add coupons"));
    assert_eq!(words(facts.said.as_ref()), Some("I look at the cart."));
}
