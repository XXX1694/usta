use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, EventId, SessionId, Store, TaskSession, TraceEvent, TraceKind,
    TracePayload, time,
};
use ade_ui::cockpit::{Fork, Forks};
use ade_ui::{Shell, ids, toasts};
use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use serde_json::json;

use crate::script::script;
use crate::support::kept::MENU;
use crate::support::stored::stand;
use crate::support::yard::{Desk, branch_of, desk};
use crate::support::{cockpit, feed, frame, open, open_session, trace, wait_until};

const TALK: &str = "6020c294-1a2b-4c3d-8e9f-001122334455";
const ANSWER: &str = "bc09e781-f597-45c7-9bff-a16ea9d35b78";
const CONTINUE_SEPARATELY: usize = 4;
const AGENT: &str = concat!(
    "case \"$*\" in *--fork-session*)\n",
    "  printf '%s\\n' \"$*\" > \"$0.copy\"\n",
    "  pwd > \"$0.copied-in\"\n",
    "  [ ! -f \"$0.refuses\" ]\n",
    "  exit $?;;\n",
    "esac\n",
    "printf '%s\\n' \"$*\" > \"$0.args\"\n",
    "pwd > \"$0.folder\"\n",
    "printf 'ready\\n'\n",
    "read line",
);

struct Talk {
    shell: Entity<Shell>,
    desk: Desk,
    agent: PathBuf,
    session: TaskSession,
    messages: [EventId; 2],
}

fn noted(agent: &Path, kind: &str) -> String {
    let mut path = agent.to_path_buf().into_os_string();
    path.push(kind);
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.trim().to_owned()
}

fn said(of: &TaskSession, words: &str, at: DateTime<Utc>) -> TraceEvent {
    let payload = TracePayload::Text {
        text: words.to_owned(),
    };
    trace(of, TraceKind::Prompt, words)
        .with_payload(payload)
        .with_timestamps(at, Some(at))
}

fn transcript(folder: &Path, [first, second]: [DateTime<Utc>; 2]) -> PathBuf {
    let line = |kind: &str, uuid: &str, parent: Option<&str>, at: DateTime<Utc>, words: &str| {
        json!({ "type": kind, "uuid": uuid, "parentUuid": parent, "timestamp": at.to_rfc3339(),
            "isSidechain": false, "message": { "role": kind, "content": words } })
        .to_string()
    };
    let lines = [
        line("user", "u1", None, first, "Add the totals"),
        line("assistant", ANSWER, Some("u1"), first, "Added"),
        line("user", "u2", Some(ANSWER), second, "Now in euros"),
        line("assistant", "a2", Some("u2"), second, "In euros"),
    ];
    let file = folder.join("talk.jsonl");
    std::fs::write(&file, lines.join("\n") + "\n").unwrap();
    file
}

fn talk(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Talk {
    let desk = desk(shell, cx);
    let agent = desk.repo.base.join("forking-agent");
    script(&agent, AGENT);
    let program = agent.to_string_lossy().into_owned();
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit
            .terminals()
            .update(cx, |terminals, _| terminals.set_shell(program));
    });
    let now = time::now();
    let times = [now - TimeDelta::minutes(9), now - TimeDelta::minutes(4)];
    let mut session = TaskSession::new("Trip totals", "Add the totals", &desk.repo.root)
        .with_project(desk.project)
        .with_agent_status(AgentStatus::Idle);
    session.agent_session = Some(TALK.to_owned());
    session.transcript = Some(transcript(&desk.repo.base, times));
    let first = said(&session, "Add the totals", times[0]);
    let second = said(&session, "Now in euros", times[1]);
    let messages = [first.id, second.id];
    let told = [first, second].map(|event| BusEvent::Trace(Arc::new(event)));
    let known = BusEvent::Session(Arc::new(session.clone()));
    feed(shell, cx, [known].into_iter().chain(told).collect());
    open_session(shell, cx, session.id);
    let whole = Forks {
        here: true,
        in_its_own: true,
    };
    wait_until(cx, "the repository to be read", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit.may_go_on_apart(session.id) == whole
        })
    });
    Talk {
        shell: shell.clone(),
        desk,
        agent,
        session,
        messages,
    }
}

impl Talk {
    fn goes_on(&self, after: EventId, in_its_own: bool, cx: &mut VisualTestContext) -> bool {
        let fork = Fork {
            of: self.session.id,
            after,
            in_its_own,
        };
        cx.update(|window, cx| {
            self.desk
                .cockpit
                .update(cx, |cockpit, cx| cockpit.goes_on_apart(fork, window, cx))
        })
    }

    fn opened(&self, cx: &mut VisualTestContext) -> TaskSession {
        let newest = |cx: &mut VisualTestContext| {
            self.desk.cockpit.read_with(cx, |cockpit, _| {
                let shown = cockpit.selected_session()?;
                (shown.id != self.session.id).then(|| TaskSession::clone(shown))
            })
        };
        wait_until(cx, "the separate session to open", |cx| {
            newest(cx).is_some() && !noted(&self.agent, ".args").is_empty()
        });
        newest(cx).unwrap()
    }
}

#[gpui_kit::test]
fn a_talk_goes_on_apart_and_the_first_one_knows_nothing_of_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let talk = talk(&shell, cx);
    assert!(talk.goes_on(talk.messages[1], false, cx));
    assert!(
        !talk.goes_on(talk.messages[1], false, cx),
        "a second click does not make a second one"
    );
    let fork = talk.opened(cx);

    let own = fork.agent_session.clone().unwrap();
    assert_ne!(own, TALK);
    let copy = noted(&talk.agent, ".copy");
    let asked = format!(
        "claude -p '/goal clear' --resume {TALK} --fork-session --session-id {own} --output-format"
    );
    assert!(copy.contains(&asked), "{copy}");
    assert!(!copy.contains("--resume-session-at"), "the whole of it");
    let started = noted(&talk.agent, ".args");
    assert!(started.contains(&format!("--resume {own}")), "{started}");
    assert!(!started.contains(TALK));

    assert_eq!(fork.title, "Trip totals, apart");
    assert_eq!(fork.project_root, talk.session.project_root);
    assert_eq!(fork.prompt, talk.session.prompt, "it is no empty chat");
    let mine = said(&fork, "And in tenge", time::now());
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(mine))]);
    let messages = |id: SessionId, cx: &mut VisualTestContext| {
        cockpit(&shell, cx).read_with(cx, |cockpit, _| {
            let timeline = cockpit.state().timeline(id);
            timeline.map_or(0, |timeline| timeline.items().len())
        })
    };
    assert_eq!(messages(talk.session.id, cx), 2);
    let original = talk.desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(talk.session.id).unwrap())
    });
    assert_eq!(original.agent_session.as_deref(), Some(TALK));
}

#[gpui_kit::test]
fn from_an_earlier_message_the_talk_ends_with_its_answer(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let talk = talk(&shell, cx);
    assert!(talk.goes_on(talk.messages[0], false, cx));
    talk.opened(cx);
    let copy = noted(&talk.agent, ".copy");
    assert!(
        copy.contains(&format!("--resume-session-at {ANSWER}")),
        "{copy}"
    );
}

#[gpui_kit::test]
fn the_menu_of_a_message_has_both_ways(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let talk = talk(&shell, cx);
    frame(cx);
    cx.update(|window, cx| window.right_click(ids::prompt(talk.messages[0]), cx));
    frame(cx);
    cx.update(|window, cx| window.within(MENU).click(CONTINUE_SEPARATELY, cx));
    let fork = talk.opened(cx);
    assert_eq!(fork.slot, None, "in the same folder");
    let copy = noted(&talk.agent, ".copy");
    assert!(
        copy.contains(&format!("--resume-session-at {ANSWER}")),
        "{copy}"
    );
}

#[gpui_kit::test]
fn in_its_own_worktree_it_begins_where_the_first_one_stands(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let talk = talk(&shell, cx);
    talk.desk.repo.git(&["checkout", "--quiet", "-b", "totals"]);
    talk.desk.repo.write("src/totals.txt", "42\n");
    talk.desk.repo.commit_all("totals");
    wait_until(cx, "the new commit to be seen", |cx| {
        let head = talk.desk.repo.git(&["rev-parse", "HEAD"]);
        talk.desk.cockpit.read_with(cx, |cockpit, _| {
            let session = cockpit.state().session(talk.session.id).unwrap();
            let git = cockpit.git_of(session);
            git.is_some_and(|git| git.snapshot.head.as_deref() == Some(head.trim()))
        })
    });
    talk.desk.repo.write("src/draft.txt", "half done\n");
    assert!(talk.goes_on(talk.messages[1], true, cx));
    let fork = talk.opened(cx);
    assert!(fork.slot.is_some());
    let draft = std::fs::read_to_string(fork.project_root.join("src/draft.txt"));
    assert_eq!(draft.unwrap(), "half done\n", "and with what it did not");
    assert_ne!(fork.project_root, talk.session.project_root);
    let total = std::fs::read_to_string(fork.project_root.join("src/totals.txt"));
    assert_eq!(total.unwrap(), "42\n", "with what the first one committed");
    assert_ne!(branch_of(&fork.project_root), "totals");
    let folder = |kind: &str| PathBuf::from(noted(&talk.agent, kind));
    assert_eq!(folder(".copied-in"), fork.project_root);
    assert_eq!(folder(".folder"), fork.project_root);
}

#[gpui_kit::test]
fn what_cannot_be_copied_starts_nothing_and_says_so(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let talk = talk(&shell, cx);
    let count = |cx: &mut VisualTestContext| {
        cockpit(&shell, cx).read_with(cx, |cockpit, _| cockpit.state().sessions().len())
    };
    let told = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let shown = toasts::shown(cx);
            shown.first().map(|toast| toast.message().to_string())
        })
    };
    std::fs::write(talk.session.transcript.as_ref().unwrap(), "{}\n").unwrap();
    assert!(talk.goes_on(talk.messages[0], false, cx));
    wait_until(cx, "the lost place to be told", |cx| {
        told(cx).is_some_and(|told| told.starts_with("Claude Code no longer has this place"))
    });
    assert!(noted(&talk.agent, ".copy").is_empty(), "nothing was asked");

    let mut refuses = talk.agent.clone().into_os_string();
    refuses.push(".refuses");
    std::fs::write(refuses, "").unwrap();
    assert!(talk.goes_on(talk.messages[1], false, cx));
    wait_until(cx, "the refusal to be told", |cx| {
        told(cx).is_some_and(|told| told.starts_with("Claude Code did not make the copy"))
    });
    assert_eq!(count(cx), 1);
    let _ = &talk.shell;
}

#[gpui_kit::test]
fn the_history_goes_along_into_the_store(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    stand.opens(cx);
    let shell = stand.shell.clone();
    let talk = talk(&shell, cx);
    for event in [talk.messages[0], talk.messages[1]] {
        let known = talk.desk.cockpit.read_with(cx, |cockpit, _| {
            let timeline = cockpit.state().timeline(talk.session.id).unwrap();
            timeline.event(event).cloned().unwrap()
        });
        stand.bus.publish(BusEvent::Trace(known));
    }
    stand.bus.publish_session(talk.session.clone());
    let store = Store::open(&stand.file()).unwrap();
    wait_until(cx, "the talk to be kept", |_| {
        store.trace_events(talk.session.id).unwrap().len() == 2
    });
    assert!(talk.goes_on(talk.messages[0], false, cx));
    let fork = talk.opened(cx);
    let kept = store.trace_events(fork.id).unwrap();
    let words: Vec<&str> = kept.iter().map(|event| event.summary.as_str()).collect();
    assert_eq!(words, ["Add the totals"]);
    assert_eq!(store.trace_events(talk.session.id).unwrap().len(), 2);
    wait_until(cx, "the history to be shown", |cx| {
        talk.desk.cockpit.read_with(cx, |cockpit, _| {
            let timeline = cockpit.state().timeline(fork.id);
            timeline.is_some_and(|timeline| timeline.items().len() == 1)
        })
    });
}
