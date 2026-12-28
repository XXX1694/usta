use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, DiffStat, GateStatus, Project, Store, TaskSession, ToolStatus,
    TraceEvent, TraceKind, TracePayload, time,
};
use ade_ui::cockpit::Cockpit;
use ade_ui::{Shell, ids};
use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use serde_json::json;
use tempfile::TempDir;

use crate::support::board::label;
use crate::support::{cockpit, feed, frame, open, project, session, trace, wait_until};

struct Talk {
    of: TaskSession,
    at: DateTime<Utc>,
    said: Vec<BusEvent>,
}

impl Talk {
    fn of(project: &Project, title: &str) -> Self {
        let of = session(project, title, AgentStatus::Idle);
        let of = of.with_tasks(Vec::new()).with_diff(DiffStat::default());
        Self {
            of,
            at: time::now() - TimeDelta::hours(1),
            said: Vec::new(),
        }
    }

    fn puts(&mut self, event: TraceEvent) -> BusEvent {
        self.at += TimeDelta::seconds(1);
        let event = event.with_timestamps(self.at, Some(self.at));
        let event = BusEvent::Trace(Arc::new(event));
        self.said.push(event.clone());
        event
    }

    fn says(&mut self, kind: TraceKind, text: &str) -> BusEvent {
        let text = text.to_owned();
        let said = trace(&self.of, kind, &text).with_payload(TracePayload::Text { text });
        self.puts(said)
    }

    fn asked(mut self, request: &str) -> Self {
        self.says(TraceKind::Prompt, request);
        self
    }

    fn read(mut self, file: &str) -> Self {
        let payload = TracePayload::Tool {
            tool: "Read".to_owned(),
            input: json!({ "file_path": file }),
            output: Some("total = sum".to_owned()),
            status: ToolStatus::Completed,
        };
        let read = trace(&self.of, TraceKind::ToolCall, file).with_payload(payload);
        self.puts(read);
        self
    }

    fn edited(mut self, file: &str) -> Self {
        let payload = TracePayload::FileEdit {
            path: file.to_owned(),
            added: 1,
            removed: 0,
            diff: String::new(),
        };
        let edit = trace(&self.of, TraceKind::FileEdit, file).with_payload(payload);
        self.puts(edit);
        self
    }

    fn answered(mut self, answer: &str) -> Self {
        self.says(TraceKind::Message, answer);
        self
    }

    fn passes(&mut self, check: &str) -> BusEvent {
        let payload = TracePayload::Gate {
            check: check.to_owned(),
            command: check.to_owned(),
            status: GateStatus::Passed,
            output: String::new(),
            ended: None,
        };
        let checked = trace(&self.of, TraceKind::GateCheck, check).with_payload(payload);
        self.puts(checked)
    }
}

struct Restarted<'a> {
    _folder: TempDir,
    store: Arc<Store>,
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    cx: &'a mut VisualTestContext,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum First {
    TheStore,
    TheSessions,
}

fn restarted<'a>(
    shop: &Project,
    talks: &[&Talk],
    first: First,
    cx: &'a mut TestAppContext,
) -> Restarted<'a> {
    let folder = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&folder.path().join("usta.db")).unwrap());
    let mut known = vec![BusEvent::Project(Arc::new(shop.clone()))];
    for talk in talks {
        known.push(BusEvent::Session(Arc::new(talk.of.clone())));
        store.record(&talk.said).unwrap();
    }
    store.record(&known).unwrap();
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let cockpit = cockpit(&shell, cx);
    if first == First::TheSessions {
        feed(&shell, cx, known.clone());
    }
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(Arc::clone(&store), cx));
    if first == First::TheStore {
        feed(&shell, cx, known);
    }
    Restarted {
        _folder: folder,
        store,
        shell,
        cockpit,
        cx,
    }
}

impl Restarted<'_> {
    fn row_of(&mut self, of: &TaskSession) -> String {
        frame(self.cx);
        label(self.cx, ids::sidebar_session(of.id)).unwrap_or_default()
    }

    fn waits_for_the_row(&mut self, of: &TaskSession, words: &str) {
        let (cockpit, id) = (self.cockpit.clone(), of.id);
        wait_until(self.cx, words, |cx| {
            cockpit.update(cx, |_, cx| cx.notify());
            frame(cx);
            let told = label(cx, ids::sidebar_session(id));
            told.is_some_and(|told| told.contains(words))
        });
    }

    fn holds_the_talk_of(&mut self, of: &TaskSession) -> bool {
        let cockpit = &self.cockpit;
        cockpit.read_with(self.cx, |cockpit, _| {
            cockpit.state().timeline(of.id).is_some()
        })
    }

    fn hears(&mut self, events: Vec<BusEvent>) {
        self.store.record(&events).unwrap();
        feed(&self.shell, self.cx, events);
    }

    fn misses(&mut self, events: &[BusEvent]) {
        self.store.record(events).unwrap();
        let missed = vec![BusRecv::Lagged(events.len() as u64)];
        self.cockpit
            .update(self.cx, |cockpit, cx| cockpit.receive(missed, cx));
        frame(self.cx);
    }
}

#[gpui_kit::test]
fn a_session_nobody_opened_says_after_a_restart_what_its_last_turn_was(cx: &mut TestAppContext) {
    let shop = project("shop");
    let only_answered = Talk::of(&shop, "Where is the total rounded")
        .asked("Add a cappuccino for 1100")
        .edited("/work/shop/menu.js")
        .answered("Added.")
        .asked("Where is the total rounded?")
        .read("/work/shop/basket.js")
        .answered("In basket.js, line 12.");
    let edited = Talk::of(&shop, "Cappuccino")
        .asked("Add a cappuccino for 1100")
        .edited("/work/shop/menu.js")
        .answered("Added.");
    let asks = Talk::of(&shop, "Rounding")
        .asked("Round the total")
        .read("/work/shop/basket.js")
        .answered("Up or down?");
    let mut window = restarted(
        &shop,
        &[&only_answered, &edited, &asks],
        First::TheStore,
        cx,
    );

    window.waits_for_the_row(&only_answered.of, "Answered, no files changed");
    window.waits_for_the_row(&edited.of, "Finished, not checked");
    window.waits_for_the_row(&asks.of, "Asks you");
    for talk in [&only_answered, &edited, &asks] {
        assert!(!window.holds_the_talk_of(&talk.of), "nobody opened it");
    }
    let (cockpit, asking) = (window.cockpit.clone(), asks.of.id);
    let waits_on_home = cockpit.read_with(window.cx, |cockpit, _| cockpit.asks_at_rest(asking));
    assert!(waits_on_home, "Home counts it among those that ask");
}

#[gpui_kit::test]
fn what_is_heard_after_the_restart_goes_on_from_the_turn_that_was_kept(cx: &mut TestAppContext) {
    let shop = project("shop");
    let mut talk = Talk::of(&shop, "Where is the total rounded")
        .asked("Where is the total rounded?")
        .read("/work/shop/basket.js")
        .answered("In basket.js, line 12.");
    let mut window = restarted(&shop, &[&talk], First::TheSessions, cx);
    window.waits_for_the_row(&talk.of, "Answered, no files changed");

    let checked = talk.passes("lint");
    window.hears(vec![checked]);
    assert!(window.holds_the_talk_of(&talk.of), "the check was heard");
    let told = window.row_of(&talk.of);
    assert!(
        told.contains("Answered, no files changed"),
        "a talk that does not reach back to its request goes on from the kept turn: {told}"
    );

    let again = talk.says(TraceKind::Prompt, "And the tax?");
    talk = talk.edited("/work/shop/basket.js");
    let edit = talk.said.last().unwrap().clone();
    window.hears(vec![again, edit]);
    window.waits_for_the_row(&talk.of, "Finished, not checked");
}

#[gpui_kit::test]
fn a_session_at_work_over_the_restart_says_its_turn_when_it_rests(cx: &mut TestAppContext) {
    let shop = project("shop");
    let mut talk = Talk::of(&shop, "Where is the total rounded")
        .asked("Where is the total rounded?")
        .read("/work/shop/basket.js");
    talk.of.agent_status = AgentStatus::Working;
    let mut window = restarted(&shop, &[&talk], First::TheStore, cx);

    let answer = talk.says(TraceKind::Message, "In basket.js, line 12.");
    let mut rested = talk.of.clone();
    rested.agent_status = AgentStatus::Idle;
    rested.touch();
    window.hears(vec![answer, BusEvent::Session(Arc::new(rested.clone()))]);

    window.waits_for_the_row(&rested, "Answered, no files changed");
}

#[gpui_kit::test]
fn a_turn_the_window_missed_is_read_again(cx: &mut TestAppContext) {
    let shop = project("shop");
    let mut talk = Talk::of(&shop, "Where is the total rounded")
        .asked("Where is the total rounded?")
        .read("/work/shop/basket.js")
        .answered("In basket.js, line 12.");
    let mut window = restarted(&shop, &[&talk], First::TheStore, cx);
    window.waits_for_the_row(&talk.of, "Answered, no files changed");

    let heard = talk.said.len();
    talk = talk
        .asked("Round every price")
        .edited("/work/shop/menu.js")
        .answered("Rounded.");
    window.misses(&talk.said[heard..]);

    window.waits_for_the_row(&talk.of, "Finished, not checked");
}

fn edits_and_reads(mut talk: Talk, reads: usize) -> Talk {
    talk = talk
        .asked("Add a cappuccino for 1100")
        .edited("/work/shop/menu.js");
    for file in 0..reads {
        talk = talk.read(&format!("/work/shop/prices/{file}.js"));
    }
    talk.answered("Added.")
}

fn rested(of: &TaskSession) -> BusEvent {
    let mut rested = of.clone();
    rested.touch();
    BusEvent::Session(Arc::new(rested))
}

#[gpui_kit::test]
fn a_long_turn_heard_after_the_restart_is_not_told_by_the_turn_before(cx: &mut TestAppContext) {
    let shop = project("shop");
    let mut talk = Talk::of(&shop, "Where is the total rounded")
        .asked("Where is the total rounded?")
        .read("/work/shop/basket.js")
        .answered("In basket.js, line 12.");
    let mut window = restarted(&shop, &[&talk], First::TheStore, cx);
    window.waits_for_the_row(&talk.of, "Answered, no files changed");

    let heard = talk.said.len();
    talk = edits_and_reads(talk, 700);
    let mut news = talk.said[heard..].to_vec();
    news.push(rested(&talk.of));
    window.hears(news);

    window.waits_for_the_row(&talk.of, "Finished");
    let told = window.row_of(&talk.of);
    assert!(
        !told.contains("no files changed"),
        "it edited a file: {told}"
    );
}

#[gpui_kit::test]
fn a_turn_whose_beginning_left_the_memory_does_not_pass_for_an_answer(cx: &mut TestAppContext) {
    let shop = project("shop");
    let mut talk = Talk::of(&shop, "Cappuccino");
    let mut window = restarted(&shop, &[&talk], First::TheStore, cx);

    talk = edits_and_reads(talk, 700);
    let mut news = talk.said.clone();
    news.push(rested(&talk.of));
    window.hears(news);

    window.waits_for_the_row(&talk.of, "Finished");
    let told = window.row_of(&talk.of);
    assert!(
        !told.contains("no files changed"),
        "it edited a file: {told}"
    );
}

#[gpui_kit::test]
fn a_turn_cut_in_memory_is_read_whole_from_the_history_again(cx: &mut TestAppContext) {
    let shop = project("shop");
    let mut talk = Talk::of(&shop, "Where is the total rounded")
        .asked("Where is the total rounded?")
        .read("/work/shop/basket.js")
        .answered("In basket.js, line 12.");
    let mut window = restarted(&shop, &[&talk], First::TheStore, cx);
    window.waits_for_the_row(&talk.of, "Answered, no files changed");

    let heard = talk.said.len();
    talk = talk.asked("And the tax?");
    for file in 0..400 {
        talk = talk.read(&format!("/work/shop/taxes/{file}.js"));
    }
    talk = talk.answered("In tax.js.");
    let before = talk.said.len();
    talk = edits_and_reads(talk, 597);
    assert_eq!(talk.said.len() - before, 600, "as long as a turn may be");
    let mut news = talk.said[heard..].to_vec();
    news.push(rested(&talk.of));
    window.hears(news);

    let kept = window.cockpit.read_with(window.cx, |cockpit, _| {
        let told = cockpit.state().timeline(talk.of.id).unwrap();
        (told.trimmed() > 0, told.len())
    });
    assert!(
        kept.0,
        "the beginning of the turn left the memory: {kept:?}"
    );
    window.waits_for_the_row(&talk.of, "Finished, not checked");
}

#[gpui_kit::test]
fn what_goes_on_without_a_request_and_leaves_the_memory_is_read_again(cx: &mut TestAppContext) {
    let shop = project("shop");
    let mut talk = Talk::of(&shop, "Where is the total rounded")
        .asked("Where is the total rounded?")
        .read("/work/shop/basket.js")
        .answered("In basket.js, line 12.");
    let mut window = restarted(&shop, &[&talk], First::TheStore, cx);
    window.waits_for_the_row(&talk.of, "Answered, no files changed");

    let heard = talk.said.len();
    talk = talk.edited("/work/shop/menu.js");
    for file in 0..700 {
        talk = talk.read(&format!("/work/shop/prices/{file}.js"));
    }
    let mut news = talk.said[heard..].to_vec();
    news.push(rested(&talk.of));
    window.hears(news);

    window.waits_for_the_row(&talk.of, "Finished");
    let told = window.row_of(&talk.of);
    assert!(
        !told.contains("no files changed"),
        "it edited a file: {told}"
    );
}
