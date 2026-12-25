use std::sync::Arc;

use ade_core::{
    EventId, SessionId, Timeline, TimelineItem, ToolStatus, TraceEvent, TraceKind, TracePayload,
};
use chrono::DateTime;
use serde_json::json;

use crate::common::rows::{command, event};

const LIMIT: usize = 600;

struct Chat {
    session: SessionId,
    timeline: Timeline,
    second: i64,
}

impl Chat {
    fn new() -> Self {
        Self {
            session: SessionId::new(),
            timeline: Timeline::default(),
            second: 1_790_000_000,
        }
    }

    fn hear(&mut self, event: TraceEvent, is_over: bool) -> EventId {
        self.second += 1;
        let at = DateTime::from_timestamp(self.second, 0).unwrap();
        let id = event.id;
        let event = event.with_timestamps(at, is_over.then_some(at));
        self.timeline.apply(Arc::new(event));
        if self.timeline.holds_more_than(LIMIT) {
            self.timeline.keep_events(LIMIT * 3 / 4);
        }
        id
    }

    fn says(&mut self, kind: TraceKind, words: &str) -> EventId {
        self.hear(event(self.session, kind, words), true)
    }

    fn launches(&mut self, task: &str) -> EventId {
        let launch = event(self.session, TraceKind::Subagent, task);
        let launch = launch.with_payload(TracePayload::Tool {
            tool: "Agent".to_owned(),
            input: json!({ "subagent_type": "builder", "description": task }),
            output: None,
            status: ToolStatus::Running,
        });
        self.hear(launch, false)
    }

    fn step_of(&mut self, agent: Option<EventId>, step: usize) -> EventId {
        let mut event = command(self.session, &format!("step {step}"), Some(0), "ok");
        event.parent_id = agent;
        self.hear(event, true)
    }

    fn tells(&self, id: EventId) -> bool {
        self.timeline.event(id).is_some()
    }

    fn prompts(&self) -> Vec<EventId> {
        let items = self.timeline.items().iter();
        let prompts = items.filter(|item| item.is_prompt());
        prompts.map(TimelineItem::key).collect()
    }
}

#[test]
fn subagents_at_work_do_not_push_the_chat_out() {
    for (agents, steps) in [(1, 700), (4, 200), (10, 60), (20, 60)] {
        let mut chat = Chat::new();
        for number in 0..20 {
            chat.says(TraceKind::Prompt, &format!("task {number}"));
            chat.says(TraceKind::Message, &format!("done {number}"));
        }
        let first = chat.prompts()[0];
        let asked = chat.says(TraceKind::Prompt, "Split the work");
        let told = chat.says(TraceKind::Message, "I start them at once");
        let crew: Vec<EventId> = (0..agents)
            .map(|number| chat.launches(&format!("part {number}")))
            .collect();
        for step in 0..steps {
            for agent in &crew {
                chat.step_of(Some(*agent), step);
            }
        }
        assert!(chat.tells(asked) && chat.tells(told), "{agents} agents");
        assert!(chat.tells(first), "nothing had to go for {agents} agents");
        assert!(chat.timeline.begins_with().is_some());
    }
}

#[test]
fn a_cut_keeps_the_last_request_and_knows_where_the_rest_goes_on() {
    let mut chat = Chat::new();
    let earlier = chat.says(TraceKind::Prompt, "Something before");
    let asked = chat.says(TraceKind::Prompt, "Port everything");
    let mut said = Vec::new();
    for number in 0..700 {
        said.push(chat.says(TraceKind::Message, &format!("words {number}")));
    }
    assert!(!chat.tells(earlier));
    assert_eq!(chat.prompts(), [asked]);
    assert_eq!(chat.timeline.pinned_at_front(), 1);
    let first = said.iter().find(|id| chat.tells(**id)).unwrap();
    let begins = chat.timeline.begins_with().unwrap().id;
    assert_eq!(begins, *first, "what is missing lies between the two");

    let next = chat.says(TraceKind::Prompt, "And now the tests");
    for number in 0..700 {
        chat.says(TraceKind::Message, &format!("more words {number}"));
    }
    assert_eq!(chat.prompts(), [next]);
}

#[test]
fn a_chat_begins_where_the_page_that_was_read_begins() {
    let mut chat = Chat::new();
    let asked = chat.says(TraceKind::Prompt, "Port everything");
    let mut told = Vec::new();
    for number in 0..700 {
        chat.second += 1;
        let at = DateTime::from_timestamp(chat.second, 0).unwrap();
        let words = format!("words {number}");
        let words = event(chat.session, TraceKind::Message, &words);
        let words = words.with_timestamps(at, Some(at));
        told.push(words.clone());
        chat.hear(words, true);
    }
    let known = chat.timeline.begins_with().unwrap().id;
    let known = told.iter().position(|event| event.id == known).unwrap();
    let page = &told[known - 50..known];

    chat.timeline.retell(page.iter().cloned());
    chat.timeline.begins_at(Some(page[0].id));
    let begins = chat.timeline.begins_with().unwrap().id;
    assert_eq!(begins, page[0].id);
    assert!(chat.tells(asked));

    chat.timeline.retell(told.iter().cloned());
    chat.timeline.begins_at(None);
    assert_eq!(chat.timeline.begins_with().unwrap().id, asked);
    assert_eq!(chat.timeline.len(), 701);
}

#[test]
fn a_chat_that_begins_with_an_unannounced_subagent_has_a_beginning() {
    let mut chat = Chat::new();
    let stranger = EventId::new();
    let step = chat.step_of(Some(stranger), 0);
    let gone = event(chat.session, TraceKind::Subagent, "Subagent reported back");
    let mut gone = gone.with_payload(TracePayload::Text {
        text: "Done".to_owned(),
    });
    gone.parent_id = Some(stranger);
    chat.hear(gone, true);
    assert_eq!(chat.timeline.begins_with().unwrap().id, step);
}
