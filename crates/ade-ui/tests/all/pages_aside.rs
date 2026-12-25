use std::sync::{Arc, Weak};

use ade_core::{
    AgentStatus, BusEvent, Store, TaskSession, ToolStatus, TraceEvent, TraceKind, TracePayload,
};
use ade_ui::cockpit::Cockpit;
use ade_ui::{Shell, ids};
use chrono::{DateTime, Utc};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::history_damage::hurt;
use crate::pages::{launch, spoken};
use crate::support::keys::{has_focus, press};
use crate::support::{cockpit, command, feed, frame, open, open_session, project, session, trace};

const TURNS: usize = 150;
const IN_A_TURN: usize = 25;
const STEPS: usize = 20;

struct Two {
    here: TaskSession,
    aside: TaskSession,
    store: Arc<Store>,
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    second: i64,
    is_whole: bool,
    held: Vec<Weak<TraceEvent>>,
}

fn edit(of: &TaskSession, file: usize) -> TraceEvent {
    trace(of, TraceKind::FileEdit, "Edited a file").with_payload(TracePayload::FileEdit {
        path: format!("src/total_{file}.rs"),
        added: 1,
        removed: 1,
        diff: "@@ -1 +1 @@\n-one\n+two\n".to_owned(),
    })
}

fn at_work(of: &TaskSession, number: usize) -> TraceEvent {
    let mut launched = launch(of, &format!("part {number}"));
    if let TracePayload::Tool { output, status, .. } = &mut launched.payload {
        (*output, *status) = (None, ToolStatus::Running);
    }
    launched
}

fn step_of(of: &TaskSession, agent: &TraceEvent, step: usize) -> TraceEvent {
    let mut step = command(of, &format!("make {step}"));
    step.parent_id = Some(agent.id);
    step
}

fn turn(of: &TaskSession, number: usize) -> Vec<TraceEvent> {
    let launched = at_work(of, number);
    let returned = launch(of, &format!("part {number}")).with_id(launched.id);
    let steps = (0..STEPS).map(|step| step_of(of, &launched, step));
    let mut events = vec![spoken(of, TraceKind::Prompt, format!("task {number}"))];
    events.push(launched.clone());
    events.extend(steps);
    events.push(returned);
    events.push(edit(of, number));
    events.push(spoken(of, TraceKind::Message, format!("done {number}")));
    events
}

fn two(cx: &mut TestAppContext) -> (Two, &mut VisualTestContext) {
    two_on(Store::open_in_memory().unwrap(), cx)
}

fn two_on(store: Store, cx: &mut TestAppContext) -> (Two, &mut VisualTestContext) {
    let harbor = project("harbor_app");
    let here = session(&harbor, "Biometric unlock", AgentStatus::Idle);
    let aside = session(&harbor, "Currency picker", AgentStatus::Idle);
    let known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(here.clone())),
        BusEvent::Session(Arc::new(aside.clone())),
    ];
    let store = Arc::new(store);
    store.record(&known).unwrap();
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(Arc::clone(&store), cx));
    feed(&shell, cx, known);
    open_session(&shell, cx, here.id);
    let two = Two {
        here,
        aside,
        store,
        shell,
        cockpit,
        second: 0,
        is_whole: true,
        held: Vec::new(),
    };
    (two, cx)
}

impl Two {
    fn at(&mut self) -> DateTime<Utc> {
        self.second += 1;
        DateTime::from_timestamp(1_790_000_000 + self.second, 0).unwrap()
    }

    fn works(&mut self, of: &TaskSession, number: usize, cx: &mut VisualTestContext) {
        self.hears(turn(of, number), cx);
    }

    fn hears(&mut self, events: Vec<TraceEvent>, cx: &mut VisualTestContext) {
        let mut told = Vec::new();
        for event in events {
            let at = self.at();
            let runs = matches!(&event.payload, TracePayload::Tool { status, .. }
                if *status == ToolStatus::Running);
            let event = Arc::new(event.with_timestamps(at, (!runs).then_some(at)));
            self.held.push(Arc::downgrade(&event));
            told.push(BusEvent::Trace(event));
        }
        if self.is_whole {
            self.store.record(&told).unwrap();
        }
        feed(&self.shell, cx, told);
    }

    fn changed(&self, of: &TaskSession, cx: &mut VisualTestContext) -> usize {
        self.cockpit.read_with(cx, |cockpit, _| {
            cockpit.state().timeline(of.id).unwrap().edited_count()
        })
    }

    fn goes_to_the_beginning(&self, cx: &mut VisualTestContext) {
        press(cx, "cmd-l");
        while !has_focus(cx, ids::FEED_KEYS) {
            press(cx, "shift-tab");
        }
        press(cx, "home");
        frame(cx);
        frame(cx);
    }

    fn held(&self) -> usize {
        let held = self.held.iter().filter(|event| event.strong_count() > 0);
        held.count()
    }

    fn files(&self, of: &TaskSession, cx: &mut VisualTestContext) -> usize {
        self.cockpit.read_with(cx, |cockpit, _| {
            let told = cockpit.state().timeline(of.id).unwrap();
            told.edited_files().len()
        })
    }

    fn rows(&self, of: &TaskSession, cx: &mut VisualTestContext) -> usize {
        self.cockpit.read_with(cx, |cockpit, _| {
            cockpit.state().timeline(of.id).unwrap().len()
        })
    }
}

#[gpui_kit::test]
fn what_a_session_aside_holds_does_not_grow_with_its_age(cx: &mut TestAppContext) {
    let (mut two, cx) = two(cx);
    let aside = two.aside.clone();
    let mut most = 0;
    for number in 0..TURNS {
        two.works(&aside, number, cx);
        most = most.max(two.held());
    }
    assert_eq!(two.held.len(), TURNS * IN_A_TURN);
    assert!(most <= 600 + IN_A_TURN, "{most} events are held");
}

#[gpui_kit::test]
fn what_the_session_in_front_holds_has_an_end_too(cx: &mut TestAppContext) {
    let (mut two, cx) = two(cx);
    let here = two.here.clone();
    let mut most = 0;
    for number in 0..TURNS {
        two.works(&here, number, cx);
        most = most.max(two.held());
    }
    assert!(two.rows(&here, cx) < 1_000, "rows alone would not cut it");
    assert!(most <= 3_000 + IN_A_TURN + TURNS, "{most} events are held");
    assert_eq!(two.files(&here, cx), TURNS);
}

#[gpui_kit::test]
fn a_session_that_was_aside_tells_everything_when_it_is_opened(cx: &mut TestAppContext) {
    let (mut two, cx) = two(cx);
    let aside = two.aside.clone();
    for number in 0..TURNS {
        two.works(&aside, number, cx);
    }
    assert!(two.files(&aside, cx) < TURNS);
    open_session(&two.shell, cx, aside.id);
    frame(cx);
    assert_eq!(two.files(&aside, cx), TURNS, "every edit is counted again");
    let earlier = two.cockpit.read_with(cx, |cockpit, _| {
        assert!(cockpit.has_earlier(aside.id));
        cockpit.earlier_prompts(aside.id).next().map(str::to_owned)
    });
    assert!(earlier.is_some(), "the arrow up finds the earlier messages");

    two.goes_to_the_beginning(cx);
    assert_eq!(two.rows(&aside, cx), TURNS * 4);
    assert_eq!(two.files(&aside, cx), TURNS);
}

#[gpui_kit::test]
fn without_a_history_on_the_disk_a_session_aside_keeps_what_it_has(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let aside = session(&harbor, "Currency picker", AgentStatus::Idle);
    let (shell, cx) = open(cx, None);
    let known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(aside.clone())),
    ];
    feed(&shell, cx, known);
    let told = (0..40).flat_map(|number| turn(&aside, number));
    let told = told.map(|event| BusEvent::Trace(Arc::new(event))).collect();
    feed(&shell, cx, told);
    let rows = cockpit(&shell, cx).read_with(cx, |cockpit, _| {
        cockpit.state().timeline(aside.id).unwrap().len()
    });
    assert_eq!(rows, 40 * 4);
}

#[gpui_kit::test]
fn a_chat_aside_keeps_its_task_while_ten_agents_work(cx: &mut TestAppContext) {
    let (mut two, cx) = two(cx);
    let aside = two.aside.clone();
    for number in 0..TURNS {
        two.works(&aside, number, cx);
    }
    let asked = spoken(&aside, TraceKind::Prompt, "Split the work".to_owned());
    let task = asked.id;
    let mut told = vec![asked];
    let crew: Vec<TraceEvent> = (0..10).map(|agent| at_work(&aside, agent)).collect();
    told.extend(crew.iter().cloned());
    for step in 0..60 {
        told.extend(crew.iter().map(|agent| step_of(&aside, agent, step)));
    }
    two.hears(told, cx);

    open_session(&two.shell, cx, aside.id);
    frame(cx);
    let (tells, goes_back) = two.cockpit.read_with(cx, |cockpit, _| {
        let told = cockpit.state().timeline(aside.id).unwrap();
        (told.event(task).is_some(), cockpit.has_earlier(aside.id))
    });
    assert!(tells, "the task they work on is told");
    assert!(goes_back, "and what came before it can be read");
    two.goes_to_the_beginning(cx);
    assert_eq!(two.rows(&aside, cx), TURNS * 4 + 11);
}

#[gpui_kit::test]
fn a_task_worked_on_for_long_is_told_and_the_gap_after_it_is_read(cx: &mut TestAppContext) {
    let (mut two, cx) = two(cx);
    let aside = two.aside.clone();
    let asked = spoken(&aside, TraceKind::Prompt, "Port everything".to_owned());
    let task = asked.id;
    let words = (0..1_000).map(|at| spoken(&aside, TraceKind::Message, format!("words {at}")));
    two.hears(std::iter::once(asked).chain(words).collect(), cx);

    open_session(&two.shell, cx, aside.id);
    frame(cx);
    let first = two.cockpit.read_with(cx, |cockpit, _| {
        cockpit.state().timeline(aside.id).unwrap().items()[0].key()
    });
    assert_eq!(first, task);
    assert!(two.rows(&aside, cx) < 700);
    two.goes_to_the_beginning(cx);
    assert_eq!(two.rows(&aside, cx), 1_001);
}

#[gpui_kit::test]
fn a_damaged_history_takes_nothing_more_from_a_chat_aside(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let (mut two, cx) = two_on(Store::open(&file).unwrap(), cx);
    let (here, aside) = (two.here.clone(), two.aside.clone());
    for number in 0..TURNS {
        two.works(&aside, number, cx);
    }
    assert!(two.files(&aside, cx) < TURNS);
    assert_eq!(two.changed(&aside, cx), TURNS, "the number stays true");

    hurt(&file);
    two.is_whole = false;
    open_session(&two.shell, cx, aside.id);
    frame(cx);
    let is_told = |cockpit: &Cockpit| cockpit.fault_of_saving().is_some();
    assert!(two.cockpit.read_with(cx, |cockpit, _| is_told(cockpit)));
    assert_eq!(two.changed(&aside, cx), TURNS, "also when it is not read");

    open_session(&two.shell, cx, here.id);
    let before = two.rows(&aside, cx);
    for number in TURNS..TURNS + 40 {
        two.works(&aside, number, cx);
    }
    assert_eq!(two.rows(&aside, cx), before + 40 * 4, "nothing goes now");
}
