use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use crate::common::{projects, sessions, traces};
use ade_core::{
    AgentStatus, AskedKind, BusEvent, GateStatus, PermissionDecision, QuestionAnswer, Scene,
    SessionId, Staged, SubagentState, TaskSession, Timeline, TimelineItem, TracePayload, UserReply,
};

fn timeline(events: &[BusEvent], session: SessionId) -> Timeline {
    let own = traces(events)
        .into_iter()
        .filter(|event| event.session_id == session);
    Timeline::from_events(own)
}

fn shown(staged: &Staged) -> (Arc<TaskSession>, Timeline) {
    let id = staged.shown.unwrap();
    let session = sessions(&staged.events)
        .into_iter()
        .find(|session| session.id == id)
        .unwrap();
    (session, timeline(&staged.events, id))
}

fn cards(timeline: &Timeline) -> Vec<TimelineItem> {
    timeline
        .items()
        .iter()
        .filter(|item| item.awaits_user())
        .cloned()
        .collect()
}

fn signed(diff: &str, sign: char) -> u32 {
    let lines = diff.lines().filter(|line| line.starts_with(sign)).count();
    u32::try_from(lines).unwrap()
}

#[test]
fn every_scene_has_a_name_that_finds_it() {
    let names: BTreeSet<&str> = Scene::ALL.iter().map(|scene| scene.name()).collect();
    assert_eq!(names.len(), Scene::ALL.len());
    for scene in Scene::ALL {
        assert_eq!(Scene::named(scene.name()), Some(scene));
    }
    assert_eq!(Scene::named("nowhere"), None);
}

#[test]
fn a_scene_is_the_same_every_time_and_announces_before_it_tells() {
    for scene in Scene::ALL {
        let (first, second) = (scene.set(), scene.set());
        assert_eq!(
            format!("{:?}", first.events),
            format!("{:?}", second.events),
            "{} differs between runs",
            scene.name()
        );
        let mut known = HashSet::new();
        let mut places = HashSet::new();
        for event in &first.events {
            match event {
                BusEvent::Project(project) => {
                    places.insert(project.id);
                }
                BusEvent::Session(session) => {
                    assert!(places.contains(&session.project_id.unwrap()));
                    assert!(known.insert(session.id), "{} is told twice", session.title);
                }
                BusEvent::Trace(trace) => {
                    assert!(known.contains(&trace.session_id));
                    assert!(trace.started_at <= Scene::held_at(), "{}", trace.summary);
                }
                BusEvent::QueueTask(task) => {
                    assert!(places.contains(&task.project_id));
                    assert!(task.session_id.is_none_or(|id| known.contains(&id)));
                }
                BusEvent::QueueRoutine(routine) => {
                    assert!(places.contains(&routine.project()));
                }
                BusEvent::QueueState(_) | BusEvent::QueueMorning(_) => {}
                BusEvent::Variants(group) => {
                    assert!(places.contains(&group.project_id));
                    let mut own = group.variants.iter();
                    assert!(own.any(|variant| known.contains(&variant.session)));
                }
                BusEvent::Proof(proof) => {
                    assert!(known.contains(&proof.session_id));
                    assert!(proof.says_something(), "{}", proof.asked);
                }
                other => panic!("{other:?} does not belong to a scene"),
            }
        }
        assert_eq!(first.shown.is_none(), scene.is_home());
        assert_eq!(first.left_at.is_some(), scene.is_after_an_absence());
        assert_eq!(first.phone.is_some(), scene.has_a_phone());
        assert!(first.shown.is_none_or(|shown| known.contains(&shown)));
    }
}

#[test]
fn the_figures_of_a_scene_agree_with_its_diffs() {
    let ours = ["Uneven splits", "Invoice table", "Offline queue"];
    for scene in Scene::ALL {
        let staged = scene.set();
        for session in sessions(&staged.events) {
            let told = timeline(&staged.events, session.id);
            let files = told.file_changes();
            if files.is_empty() {
                continue;
            }
            let sum = |count: fn(&ade_core::timeline::FileChange) -> u32| {
                files.iter().map(count).sum::<u32>()
            };
            assert_eq!(
                session.diff.added,
                sum(|file| file.added),
                "{}",
                session.title
            );
            assert_eq!(session.diff.removed, sum(|file| file.removed));
            assert_eq!(session.diff.files as usize, files.len());
            if !ours.iter().any(|title| session.title.starts_with(title)) {
                continue;
            }
            for file in files {
                let count = |sign| {
                    file.hunks
                        .iter()
                        .map(|diff| signed(diff, sign))
                        .sum::<u32>()
                };
                assert_eq!(
                    (count('+'), count('-')),
                    (file.added, file.removed),
                    "{}",
                    file.path
                );
            }
        }
    }
}

#[test]
fn the_chat_is_in_the_middle_of_its_work() {
    let staged = Scene::Chat.set();
    let (session, told) = shown(&staged);
    assert_eq!(session.agent_status, AgentStatus::Working);
    assert!(session.orchestrates);
    assert_eq!(
        (session.task_progress().done, session.task_progress().total),
        (3, 5)
    );
    assert!(staged.turns.iter().any(|(id, _)| *id == session.id));

    let texts = |wanted: fn(&TimelineItem) -> bool| -> Vec<String> {
        told.items()
            .iter()
            .filter(|item| wanted(item))
            .filter_map(|item| match &told.event(item.key())?.payload {
                TracePayload::Text { text } => Some(text.clone()),
                _ => None,
            })
            .collect()
    };
    let prompts = texts(TimelineItem::is_prompt);
    assert_eq!(prompts.len(), 4);
    let has_cyrillic = |text: &str| {
        text.chars()
            .any(|letter| ('\u{0400}'..='\u{04FF}').contains(&letter))
    };
    assert!(
        prompts
            .iter()
            .any(|prompt| prompt.starts_with("Good, let's support"))
    );
    assert!(!prompts.iter().any(|prompt| has_cyrillic(prompt)));
    let said = texts(|item| matches!(item, TimelineItem::Text(_))).join("\n");
    assert!(!has_cyrillic(&said));
    for mark in [
        "\n## ",
        "## How",
        "\n- ",
        "\n1. ",
        "| - |",
        "```dart",
        "`Expense`",
        "](https://",
    ] {
        assert!(
            said.contains(mark) || said.starts_with(mark),
            "no {mark:?} in the text"
        );
    }

    let crew: Vec<SubagentState> = told
        .items()
        .iter()
        .filter_map(|item| match item {
            TimelineItem::Subagent(subagent) => Some(subagent.state()),
            _ => None,
        })
        .collect();
    use SubagentState::{Done, Working};
    assert_eq!(crew, [Done, Done, Working, Working, Working]);
    let checks: Vec<GateStatus> = told
        .items()
        .iter()
        .filter_map(|item| match item {
            TimelineItem::Gate(event) => match &event.payload {
                TracePayload::Gate { status, .. } => Some(*status),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(
        checks,
        [GateStatus::Failed, GateStatus::Passed, GateStatus::Passed]
    );
    let Some(TimelineItem::Row(last)) = told.items().last() else {
        panic!("the chat ends with a step");
    };
    assert!(last.is_running());
    assert!(told.items().len() > 20);
}

#[test]
fn a_new_session_has_nothing_in_it() {
    let staged = Scene::ChatStart.set();
    let (session, told) = shown(&staged);
    assert!(told.is_empty());
    assert_eq!(session.agent_status, AgentStatus::Idle);
    assert!(session.heard_at.is_some() && session.tasks.is_empty());
}

#[test]
fn home_shows_every_kind_of_session() {
    let staged = Scene::Home.set();
    let mut by_status: HashMap<AgentStatus, Vec<Arc<TaskSession>>> = HashMap::new();
    for session in sessions(&staged.events) {
        by_status
            .entry(session.agent_status)
            .or_default()
            .push(session);
    }
    let waiting = &by_status[&AgentStatus::NeedsYou];
    let mut kinds: Vec<&str> = waiting
        .iter()
        .map(|session| {
            let open = cards(&timeline(&staged.events, session.id));
            match open.as_slice() {
                [TimelineItem::Permission(_)] => "permission",
                [TimelineItem::Question(_)] => "question",
                other => panic!("{} waits with {other:?}", session.title),
            }
        })
        .collect();
    kinds.sort_unstable();
    assert_eq!(kinds, ["permission", "question"]);

    let working = &by_status[&AgentStatus::Working];
    let places: HashSet<_> = working.iter().map(|session| session.project_id).collect();
    let progress: HashSet<_> = working
        .iter()
        .map(|session| session.task_progress().percent())
        .collect();
    assert_eq!((working.len(), places.len(), progress.len()), (3, 3, 3));
    assert_eq!(by_status[&AgentStatus::ReadyForReview].len(), 1);

    let busy: HashSet<_> = sessions(&staged.events)
        .iter()
        .filter(|session| session.is_active())
        .filter_map(|session| session.project_id)
        .collect();
    let quiet = projects(&staged.events)
        .iter()
        .filter(|project| !busy.contains(&project.id))
        .count();
    assert_eq!(quiet, 2);
}

#[test]
fn every_kind_of_card_waits_for_its_answer() {
    let asked = |scene: Scene| {
        let staged = scene.set();
        let (session, told) = shown(&staged);
        assert_eq!(session.agent_status, AgentStatus::NeedsYou);
        assert!(session.attention.is_some());
        assert!(told.items().len() > 3, "{} has no history", scene.name());
        let mut open = cards(&told);
        assert_eq!(open.len(), 1, "{}", scene.name());
        told.event(open.remove(0).key()).unwrap().clone()
    };
    let kind_of = |payload: &TracePayload| match payload {
        TracePayload::Permission { asked, .. } => asked.clone().unwrap(),
        other => panic!("{other:?} is not a permission"),
    };

    let command = asked(Scene::Permission);
    let request = kind_of(&command.payload);
    assert_eq!(request.kind, AskedKind::Command);
    assert!(request.text.lines().count() > 5);
    assert!(command.subagent().is_some());

    let edit = kind_of(&asked(Scene::PermissionEdit).payload);
    assert_eq!(edit.kind, AskedKind::Change);
    assert!(edit.path.is_some());
    assert!(signed(&edit.text, '+') > 0 && signed(&edit.text, '-') > 0);

    let plan = kind_of(&asked(Scene::Plan).payload);
    assert_eq!(plan.kind, AskedKind::Plan);
    assert!(plan.text.starts_with("## "));

    let question = asked(Scene::Question);
    assert!(
        matches!(&question.payload, TracePayload::Question { options, .. } if options.len() == 3)
    );
}

#[test]
fn the_phone_is_being_checked() {
    let staged = Scene::Preview.set();
    let (session, told) = shown(&staged);
    assert_eq!(staged.phone, Some(session.id));
    let actions: Vec<String> = told
        .events_of(ade_core::RowKind::Device)
        .filter_map(|event| match &event.payload {
            TracePayload::Device { action, .. } => Some(action.clone()),
            _ => None,
        })
        .collect();
    assert!(actions.contains(&"verify_begin".to_owned()));
    assert!(actions.contains(&"check_passed".to_owned()));
    assert!(!actions.contains(&"verify_finish".to_owned()));
}

const STILL: [Scene; 13] = [
    Scene::Saves,
    Scene::Parted,
    Scene::PartedHere,
    Scene::Why,
    Scene::Looks,
    Scene::ChatStart,
    Scene::Long,
    Scene::Return,
    Scene::ReturnBusy,
    Scene::VariantsChosen,
    Scene::Guest,
    Scene::GuestPoor,
    Scene::GuestStopped,
];

#[test]
fn a_scene_moves_only_when_it_is_told_to() {
    for scene in Scene::ALL {
        let mut staged = scene.set();
        let cues = staged.player.cues_left();
        let mut events = std::mem::take(&mut staged.events);
        while staged.player.pause().is_some() {
            events.extend(staged.player.play().unwrap().events);
        }
        assert!(staged.player.play().is_none());
        let stands_still =
            STILL.contains(&scene) || scene.has_a_pr() || scene.seeks_when_it_broke();
        assert_eq!(cues == 0, stands_still, "{}", scene.name());
        let Some(shown) = staged.shown.filter(|_| cues > 0) else {
            continue;
        };
        let told = timeline(&events, shown);
        let running = told
            .items()
            .iter()
            .any(|item| matches!(item, TimelineItem::Row(row) if row.is_running()));
        assert!(!running, "{} ends with a step left open", scene.name());
    }
}

#[test]
fn an_answer_closes_the_card_and_the_agent_goes_on() {
    let mut staged = Scene::Permission.set();
    let (session, told) = shown(&staged);
    let open = cards(&told).remove(0);
    let request = match &told.event(open.key()).unwrap().payload {
        TracePayload::Permission { request_id, .. } => request_id.clone(),
        other => panic!("{other:?}"),
    };
    let allow = UserReply::Permission {
        session_id: session.id,
        request_id: request,
        decision: PermissionDecision::AllowOnce,
        reason: None,
    };
    let answered = staged.player.hear(&allow);
    assert!(
        staged.player.hear(&allow).is_empty(),
        "a card is answered once"
    );
    staged.events.extend(answered);
    assert!(cards(&timeline(&staged.events, session.id)).is_empty());
    let now = sessions(&staged.events)
        .into_iter()
        .rfind(|known| known.id == session.id)
        .unwrap();
    assert_eq!(
        (now.agent_status, now.attention.clone()),
        (AgentStatus::Working, None)
    );

    let mut staged = Scene::Question.set();
    let (session, told) = shown(&staged);
    let request = match &told.event(cards(&told)[0].key()).unwrap().payload {
        TracePayload::Question { request_id, .. } => request_id.clone(),
        other => panic!("{other:?}"),
    };
    let events = staged.player.hear(&UserReply::Question {
        session_id: session.id,
        request_id: request,
        answer: QuestionAnswer::Chosen { index: 1 },
    });
    assert!(events.iter().any(|event| matches!(
        event,
        BusEvent::Trace(trace) if matches!(
            trace.payload,
            TracePayload::Question { answer: Some(QuestionAnswer::Chosen { index: 1 }), .. }
        )
    )));

    let said = staged
        .player
        .prompt(session.id, "Also write the release note");
    assert!(said.iter().any(|event| matches!(
        event,
        BusEvent::Trace(trace) if trace.summary == "Also write the release note"
    )));
}
