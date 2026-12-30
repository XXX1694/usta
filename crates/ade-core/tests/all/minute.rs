use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, GateStatus, MINUTE_TASK, Player, QuestionAnswer, SessionId, Shows,
    Standing, SubagentState, TaskState, Teams, Telling, Timeline, TimelineItem, ToolStatus,
    TraceKind, TracePayload, UserReply, minute, time,
};
use ade_words::{Tongue, here};
use chrono::TimeDelta;

use crate::common::{sessions, traces};

const BEFORE_THE_FIRST_STEP: Duration = Duration::from_millis(200);
const BAD: [&str; 5] = ["failed", "error", "exception", "panic", "denied"];

#[derive(Default)]
struct Seen {
    events: Vec<BusEvent>,
    shows: Vec<Shows>,
    tells: Vec<Telling>,
    took: Duration,
}

impl Seen {
    fn plays(&mut self, player: &mut Player) {
        while let Some(pause) = player.pause() {
            let played = player.play().unwrap();
            self.took += pause;
            self.events.extend(played.events);
            self.shows.extend(played.shows);
            self.tells.extend(played.tells);
        }
    }
}

fn open_question(events: &[BusEvent], session: SessionId) -> Option<String> {
    let last = traces(events).into_iter().rfind(|event| {
        event.session_id == session && matches!(event.payload, TracePayload::Question { .. })
    })?;
    match &last.payload {
        TracePayload::Question {
            request_id,
            answer: None,
            ..
        } => Some(request_id.clone()),
        _ => None,
    }
}

fn whole() -> (SessionId, Seen) {
    let mut staged = minute(time::now());
    let mut seen = Seen {
        events: std::mem::take(&mut staged.events),
        ..Seen::default()
    };
    assert!(staged.player.pause().is_none(), "it waits for Start");
    let (star, begun) = staged.player.begins(MINUTE_TASK).unwrap();
    assert!(
        staged.player.begins(MINUTE_TASK).is_none(),
        "it starts once"
    );
    seen.events.extend(begun);
    seen.plays(&mut staged.player);

    let request_id = open_question(&seen.events, star).expect("the agent asks");
    assert!(
        staged.player.pause().is_none(),
        "nobody answers for a person"
    );
    assert!(staged.player.cues_left() > 0);
    seen.events.extend(staged.player.hear(&UserReply::Question {
        session_id: star,
        request_id,
        answer: QuestionAnswer::Chosen { index: 0 },
    }));
    seen.plays(&mut staged.player);
    let now = sessions(&seen.events);
    let of_star = now.iter().rfind(|session| session.id == star).unwrap();
    assert_eq!(of_star.agent_status, AgentStatus::ReadyForReview);
    assert_eq!(of_star.gate_status, GateStatus::Passed);

    assert!(staged.player.cues_left() > 0, "it waits for Commit");
    staged.player.goes_on();
    seen.plays(&mut staged.player);
    assert_eq!(staged.player.cues_left(), 0);
    (star, seen)
}

fn sounds_bad(text: &str) -> bool {
    let text = text.to_lowercase().replace("0 failed", "");
    BAD.iter().any(|bad| text.contains(bad))
}

#[test]
fn nothing_in_the_minute_has_failed() {
    let (_, seen) = whole();
    for session in sessions(&seen.events) {
        assert!(
            !matches!(
                session.agent_status,
                AgentStatus::Failed | AgentStatus::GateFailed
            ),
            "{}",
            session.title
        );
        assert_ne!(session.gate_status, GateStatus::Failed, "{}", session.title);
    }
    for event in traces(&seen.events) {
        assert!(!sounds_bad(&event.summary.to_string()), "{}", event.summary);
        match &event.payload {
            TracePayload::Gate { status, output, .. } => {
                assert_ne!(*status, GateStatus::Failed, "{}", event.summary);
                assert!(!sounds_bad(output), "{output}");
            }
            TracePayload::Command {
                exit_code, output, ..
            } => {
                assert!(exit_code.is_none_or(|code| code == 0), "{}", event.summary);
                assert!(!sounds_bad(output), "{output}");
            }
            TracePayload::Tool { status, .. } => {
                assert_ne!(*status, ToolStatus::Failed, "{}", event.summary);
            }
            TracePayload::Text { text } | TracePayload::Report { text, .. } => {
                assert!(!sounds_bad(text), "{text}");
            }
            _ => {}
        }
    }
}

#[test]
fn the_minute_tells_its_acts_in_their_order() {
    let (_, seen) = whole();
    assert_eq!(
        seen.tells,
        [
            Telling::Works,
            Telling::Oversees,
            Telling::Checks,
            Telling::Sleeps,
            Telling::Wakes,
            Telling::Calls,
            Telling::Ready,
            Telling::Over
        ]
    );
    assert_eq!(
        seen.shows,
        [
            Shows::Home,
            Shows::Phone,
            Shows::Home,
            Shows::Home,
            Shows::Home,
            Shows::Chat,
            Shows::Changes
        ]
    );
    let (least, most) = (Duration::from_secs(30), Duration::from_secs(45));
    assert!(
        (least..most).contains(&seen.took),
        "{:?} without the person",
        seen.took
    );
}

#[test]
fn the_minute_ends_with_every_step_closed_and_true_figures() {
    let (star, seen) = whole();
    let own = traces(&seen.events)
        .into_iter()
        .filter(|event| event.session_id == star);
    let told = Timeline::from_events(own);
    assert!(told.items().iter().all(|item| !item.awaits_user()));
    let helpers = told.items().iter().filter_map(|item| match item {
        TimelineItem::Subagent(helper) => Some(helper.state()),
        _ => None,
    });
    let helpers: Vec<SubagentState> = helpers.collect();
    assert_eq!(helpers, [SubagentState::Done; 4], "nobody is left at work");
    let files = told.file_changes();
    assert_eq!(files.len(), 4);
    for file in &files {
        let signed = |sign: char| -> usize {
            let lines = file.hunks.iter().flat_map(|hunk| hunk.lines());
            lines.filter(|line| line.starts_with(sign)).count()
        };
        assert_eq!(file.added as usize, signed('+'), "{}", file.path);
        assert_eq!(file.removed as usize, signed('-'), "{}", file.path);
    }
    let now = sessions(&seen.events);
    let ended = now.iter().rfind(|session| session.id == star).unwrap();
    assert_eq!(ended.task_progress().percent(), 100);
    let added: u32 = files.iter().map(|file| file.added).sum();
    assert_eq!((ended.diff.added, ended.diff.files), (added, 4));
}

#[test]
fn nobody_goes_back_to_work_after_a_report() {
    let (star, seen) = whole();
    let mut told = traces(&seen.events);
    told.retain(|event| event.session_id == star);
    let soon = time::now() + TimeDelta::seconds(1);
    for event in &told {
        assert!(
            event.started_at <= soon,
            "{:?} begins later than it is shown",
            event.summary
        );
    }
    let teams = Teams::from_events(told.iter().map(|event| &**event));
    let later = time::now() + TimeDelta::minutes(5);
    let pictures = teams.all().iter().map(|team| team.picture(later));
    let everyone: Vec<Standing> = pictures
        .flat_map(|picture| picture.members)
        .map(|member| member.standing())
        .collect();
    assert_eq!(everyone, [Standing::Done; 4]);
}

#[test]
fn whoever_is_hired_is_known_at_once() {
    let mut staged = minute(time::now());
    let (star, mut events) = staged.player.begins(MINUTE_TASK).unwrap();
    let hired = |events: &[BusEvent]| {
        let mut told = traces(events);
        told.retain(|event| event.session_id == star && event.kind == TraceKind::Subagent);
        told.len()
    };
    std::thread::sleep(BEFORE_THE_FIRST_STEP);
    while hired(&events) == 0 {
        events.extend(staged.player.play().unwrap().events);
    }
    let told = traces(&events);
    let teams = Teams::from_events(told.iter().map(|event| &**event));
    let now = teams.latest().unwrap().picture(time::now());
    assert_eq!(
        now.members.len(),
        2,
        "both stand in the team in this very frame"
    );
}

fn is_russian(text: &str) -> bool {
    text.chars().any(|letter| ('а'..='я').contains(&letter))
}

#[test]
fn the_minute_is_told_in_the_tongue_of_the_window() {
    let _here = here(Tongue::Russian);
    let (star, seen) = whole();
    for session in sessions(&seen.events) {
        assert!(is_russian(&session.title), "{}", session.title);
        let is = |state: TaskState| session.tasks.iter().find(move |task| task.state == state);
        let step = is(TaskState::InProgress).or_else(|| is(TaskState::Pending));
        let step = step.filter(|_| session.agent_status == AgentStatus::Working);
        assert!(step.is_none_or(|step| is_russian(&step.title)), "{step:?}");
    }
    let told = traces(&seen.events).into_iter();
    let told = told.filter(|event| event.session_id == star && event.kind != TraceKind::Prompt);
    for event in told {
        let said: Vec<&str> = match &event.payload {
            TracePayload::Text { text } | TracePayload::Report { text, .. } => vec![text],
            TracePayload::Question {
                question,
                options,
                about,
                ..
            } => {
                let all = options.iter().chain(about).map(String::as_str);
                all.chain([question.as_str()]).collect()
            }
            TracePayload::Device { action, detail, .. } if action == "check_passed" => vec![detail],
            TracePayload::Tool { input, .. } => input["description"].as_str().into_iter().collect(),
            _ => Vec::new(),
        };
        for text in said {
            assert!(is_russian(text), "{text}");
        }
    }
}
