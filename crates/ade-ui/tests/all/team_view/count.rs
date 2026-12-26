use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, EventId, Scene, TaskSession, ToolStatus, TraceEvent, TraceKind,
    TracePayload, time,
};
use ade_ui::cockpit::PanelTab;
use ade_ui::ids;
use ade_words::{Tongue, here};
use gpui_kit::{ElementId, TestAppContext, px};
use serde_json::json;

use super::stage::{NARROW, Set, WIDE, set};
use crate::support::pointer::bounds;
use crate::support::{feed, trace};

fn chat(set: &mut Set<'_>) -> String {
    let lead = set.key(0);
    set.label(ids::crew(lead))
}

fn in_the_headline(told: &str) -> usize {
    let mut parts = told.split(", ");
    let at_work = parts.find_map(|part| part.strip_suffix(" at work"));
    let count = at_work.filter(|count| *count != "Main agent");
    count.map_or(0, |count| count.parse().unwrap())
}

fn in_the_chat(told: &str) -> usize {
    let parts = told.split([',', '.']).map(str::trim);
    let at_work = parts.filter_map(|part| part.strip_suffix(" at work"));
    let count = at_work.map(|who| who.split(' ').next().unwrap().parse().unwrap_or(1));
    count.sum()
}

fn counts_are_one(set: &mut Set<'_>, step: usize) {
    let tab = set.at_work();
    let headline = set.label(ids::TEAM_FIGURES);
    let chat = chat(set);
    assert_eq!(in_the_headline(&headline), tab, "step {step}: {headline}");
    assert_eq!(in_the_chat(&chat), tab, "step {step}: {chat}");
}

#[gpui_kit::test]
fn the_tab_the_headline_and_the_chat_count_the_same_agents(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let steps = set.cues_left();
    assert!(steps >= 11, "{steps}");
    counts_are_one(&mut set, 0);
    for step in 1..=steps {
        set.cue(1);
        set.rest();
        counts_are_one(&mut set, step);
    }
}

#[gpui_kit::test]
fn the_chat_names_who_is_at_work(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let lead = set.key(0);
    let seen = set.label(ids::crew_told(lead));
    assert_eq!(seen, "Builder 2, Builder 3, Tester at work, 1 done");
    assert_eq!(
        set.label(ids::SESSION_THINKING),
        "Claude is waiting for agents"
    );
}

#[gpui_kit::test]
fn a_narrow_chat_counts_instead_of_cutting_the_names(cx: &mut TestAppContext) {
    let mut set = set(Scene::TeamCrowd, NARROW, cx);
    let lead = set.key(0);
    let seen = set.label(ids::crew_told(lead));
    assert_eq!(seen, "6 at work, 1 failed");
    counts_are_one(&mut set, 0);
}

#[gpui_kit::test]
fn the_team_is_named_in_the_language_that_is_spoken(cx: &mut TestAppContext) {
    let _here = here(Tongue::Russian);
    let mut set = set(Scene::Team, WIDE, cx);
    let chat = chat(&mut set);
    assert!(
        chat.starts_with("Сборщик 1 закончил, Сборщик 2 работает"),
        "{chat}"
    );
    let headline = set.label(ids::TEAM_FIGURES);
    assert_eq!(headline, "3 работают, 1 закончил");
}

fn launched(of: &TaskSession, task: &str) -> TraceEvent {
    let launch = TracePayload::Tool {
        tool: "Agent".to_owned(),
        input: json!({ "description": task, "subagent_type": "Explore" }),
        output: None,
        status: ToolStatus::Running,
    };
    let event = trace(of, TraceKind::Subagent, task).with_payload(launch);
    event.with_timestamps(time::now(), None)
}

fn by_a_nameless(agent: EventId, event: TraceEvent) -> TraceEvent {
    let mut event = event.with_parent(agent);
    event.agent = "Explore".to_owned();
    event
}

struct Three {
    session: TaskSession,
    launches: [TraceEvent; 3],
    nameless: [EventId; 3],
    told: Vec<TraceEvent>,
}

impl Three {
    fn tell(&mut self, set: &mut Set<'_>, event: TraceEvent) {
        self.told.push(event.clone());
        feed(&set.shell, set.cx, vec![BusEvent::Trace(Arc::new(event))]);
        set.rest();
    }

    fn reports(&self, at: usize, under: Option<EventId>, row: EventId) -> TraceEvent {
        let whose = under.map_or(self.nameless[at], |_| self.launches[at].id);
        let report = TracePayload::Report {
            agent: Some(format!("a{at}")),
            text: format!("Report {at}"),
            under,
            toll: None,
        };
        let event = trace(&self.session, TraceKind::Subagent, "Reported back");
        let event = event.with_id(row).with_payload(report).finished();
        by_a_nameless(whose, event)
    }

    fn comes_back(&self, at: usize) -> TraceEvent {
        let mut launch = self.launches[at].clone();
        if let TracePayload::Tool { output, status, .. } = &mut launch.payload {
            *output = Some(format!("Report {at}"));
            *status = ToolStatus::Completed;
        }
        launch.finished()
    }
}

fn alone(set: &mut Set<'_>) -> TaskSession {
    let session = set.cockpit.read_with(set.cx, |cockpit, _| {
        let state = cockpit.state();
        let mut alone = state.sessions().iter();
        let alone = alone.find(|session| state.team(session.id).is_none());
        TaskSession::clone(alone.unwrap())
    });
    let id = session.id;
    set.cockpit
        .update(set.cx, |cockpit, cx| cockpit.open_session(id, cx));
    session
}

fn three_of_one_kind(set: &mut Set<'_>) -> Three {
    let session = alone(set);
    let asked = trace(&session, TraceKind::Prompt, "Three at once").finished();
    let launches = ["Add sub", "Add mul", "Add div"].map(|task| launched(&session, task));
    let nameless = [(); 3].map(|()| EventId::new());
    let steps = nameless.map(|agent| {
        let step = trace(&session, TraceKind::Command, "ls").finished();
        by_a_nameless(agent, step)
    });
    let told = [asked].into_iter().chain(launches.clone()).chain(steps);
    let told: Vec<TraceEvent> = told.collect();
    let events = told.iter().cloned().map(Arc::new).map(BusEvent::Trace);
    feed(&set.shell, set.cx, events.collect());
    set.stands_with(|session| session.agent_status = AgentStatus::Working);
    set.turn_to(PanelTab::Team);
    set.rest();
    Three {
        session,
        launches,
        nameless,
        told,
    }
}

#[gpui_kit::test]
fn three_agents_of_one_kind_are_three_in_the_chat_too(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let three = three_of_one_kind(&mut set);
    let lead = three.launches[0].id;
    assert_eq!(set.at_work(), 3);
    assert_eq!(in_the_headline(&set.label(ids::TEAM_FIGURES)), 3);
    let told = set.label(ids::crew(lead));
    assert_eq!(told.matches(" at work").count(), 3, "{told}");
    let seen = set.label(ids::crew_told(lead));
    assert_eq!(seen, "Explorer 1, Explorer 2, Explorer 3 at work");

    let card = trace(&three.session, TraceKind::Permission, "Bash");
    let card = card.with_payload(TracePayload::Permission {
        request_id: "one".to_owned(),
        tool: "Bash".to_owned(),
        detail: "make".to_owned(),
        asked: None,
        decision: None,
        settled: None,
    });
    let card = by_a_nameless(three.nameless[1], card);
    feed(&set.shell, set.cx, vec![BusEvent::Trace(Arc::new(card))]);
    set.rest();
    assert_eq!(set.at_work(), 2);
    let headline = set.label(ids::TEAM_FIGURES);
    assert!(
        headline.starts_with("1 agent needs you, 2 at work"),
        "{headline}"
    );
    for words in [set.label(ids::crew_told(lead)), set.label(ids::crew(lead))] {
        assert_eq!(words, "Explorer needs you. 2 at work", "nobody is guessed");
    }
}

#[gpui_kit::test]
fn three_agents_of_one_kind_stay_three_once_they_are_back(cx: &mut TestAppContext) {
    let mut first = set(Scene::Team, WIDE, cx);
    let mut three = three_of_one_kind(&mut first);
    let lead = three.launches[0].id;
    for at in 0..3 {
        let row = EventId::new();
        for event in [
            three.reports(at, None, row),
            three.reports(at, Some(three.nameless[at]), row),
            three.comes_back(at),
        ] {
            three.tell(&mut first, event);
            let told = first.label(ids::crew(lead));
            let rows = told.split(", ").count();
            assert!(rows <= 3, "{at}: {told}");
            assert_eq!(in_the_chat(&told), first.at_work(), "{at}: {told}");
        }
    }
    assert_eq!(first.at_work(), 0);
    assert_eq!(first.label(ids::crew_told(lead)), "3 agents done");
    first.click(ids::crew(lead));
    for agent in three.nameless {
        assert!(!first.sees(ids::subagent(agent)), "its launch tells it");
    }
    first.click(ids::subagent(lead));
    let step = three
        .told
        .iter()
        .find(|event| event.parent_id == Some(three.nameless[0]));
    assert!(
        first.sees(ids::timeline_row(step.unwrap().id)),
        "what it did"
    );

    let mut again = set(Scene::Team, WIDE, cx);
    alone(&mut again);
    assert!(!again.sees(ids::crew(lead)), "nothing is known of them yet");
    let told = three.told.iter().cloned();
    let told = told.map(|event| BusEvent::Trace(Arc::new(event)));
    feed(&again.shell, again.cx, told.collect());
    again.stands_with(|session| session.agent_status = AgentStatus::Idle);
    assert_eq!(again.label(ids::crew_told(lead)), "3 agents done");
}

fn is_drawn_whole(set: &mut Set<'_>, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    let words = set.label(id.clone());
    let room = bounds(set.cx, id).unwrap().size.width;
    set.cx.update(|window, _| {
        let run = window.text_style().to_run(words.len());
        let system = window.text_system();
        let line = system.shape_line(words.into(), px(14.), &[run], None);
        line.width() <= room + px(0.5)
    })
}

#[gpui_kit::test]
fn whatever_does_not_fit_is_left_out_and_never_cut(cx: &mut TestAppContext) {
    for tongue in Tongue::ALL {
        let _here = here(tongue);
        for scene in [Scene::Team, Scene::TeamCrowd] {
            for size in [WIDE, (1000., 700.), NARROW] {
                let mut set = set(scene, size, cx);
                let line = ids::crew_told(set.key(0));
                let told = set.label(line.clone());
                let at_work = [" at work", " работа", " жұмыста"]
                    .iter()
                    .any(|it| told.contains(it));
                assert!(at_work, "{told} at {size:?}");
                assert!(is_drawn_whole(&mut set, line), "{told} at {size:?}");
                let beside = ids::TEAM_BESIDE_THE_FIGURE;
                let told = set.label(beside);
                assert!(is_drawn_whole(&mut set, beside), "{told} at {size:?}");
            }
        }
    }
}

#[gpui_kit::test]
fn the_narrowest_russian_line_still_says_who_works(cx: &mut TestAppContext) {
    let _here = here(Tongue::Russian);
    let mut set = set(Scene::TeamCrowd, NARROW, cx);
    let lead = set.key(0);
    let seen = set.label(ids::crew_told(lead));
    assert_eq!(seen, "6 работают, 1 не справился");
}

#[gpui_kit::test]
fn when_claude_itself_asks_it_is_named_and_not_counted(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let id = set.shown();
    let session = set.cockpit.read_with(set.cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    let card = trace(&session, TraceKind::Permission, "Bash");
    let card = card.with_payload(TracePayload::Permission {
        request_id: "one".to_owned(),
        tool: "Bash".to_owned(),
        detail: "make".to_owned(),
        asked: None,
        decision: None,
        settled: None,
    });
    feed(&set.shell, set.cx, vec![BusEvent::Trace(Arc::new(card))]);
    set.rest();
    let headline = set.label(ids::TEAM_FIGURES);
    assert_eq!(headline, "Claude needs you, 3 at work, 1 done");
}

#[gpui_kit::test]
fn two_parties_of_agents_add_up_to_the_number_on_the_tab(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let first = set.key(0);
    let id = set.shown();
    let session = set.cockpit.read_with(set.cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    let said = trace(&session, TraceKind::Message, "And one more").finished();
    let more = launched(&session, "Write the docs");
    let alone = more.id;
    let told = [said, more].map(|event| BusEvent::Trace(Arc::new(event)));
    feed(&set.shell, set.cx, told.to_vec());
    set.rest();
    let party = set.label(ids::crew(first));
    let one = set.label(ids::subagent(alone));
    assert!(one.contains("Working") || one.contains("Starting"), "{one}");
    assert_eq!(party.matches(" at work").count() + 1, set.at_work());
}
