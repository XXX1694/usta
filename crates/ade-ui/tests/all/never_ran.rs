use std::path::{Path, PathBuf};

use ade_core::{AgentStatus, Cause, SessionId, time};
use ade_ui::Shell;
use ade_ui::cockpit::Cockpit;
use chrono::TimeDelta;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::script::script;
use crate::support::agent::start;
use crate::support::failing::headline;
use crate::support::{
    agent_screen, cockpit, frame, open, open_session, use_plain_shell, wait_until,
};

pub const DIES_ONCE: &str = r#"echo start >> "$0.starts"
[ "$(wc -l < "$0.starts")" -gt 1 ] || kill -9 $$
printf 'ready\n'
exec cat"#;
const DIES_ALWAYS: &str = r#"echo start >> "$0.starts"
kill -9 $$"#;
pub const DIES_ON_A_WORD: &str = r#"echo start >> "$0.starts"
while [ ! -e "$0.dies" ]; do sleep 0.02; done
kill -9 $$"#;
const SPEAKS_AND_DIES: &str = r#"echo start >> "$0.starts"
printf 'almost there\n'
sleep 0.3
kill -9 $$"#;

fn begins(
    does: &str,
    shell: &Entity<Shell>,
    folder: &Path,
    cx: &mut VisualTestContext,
) -> (Entity<Cockpit>, SessionId) {
    use_plain_shell(shell, cx);
    let agent = folder.join("agent");
    script(&agent, does);
    let program = agent.to_string_lossy().into_owned();
    let cockpit = cockpit(shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        let terminals = cockpit.terminals();
        terminals.update(cx, |terminals, _| terminals.set_shell(program));
    });
    time::hold(time::now());
    let id = start(&cockpit, folder, cx);
    (cockpit, id)
}

fn beside(program: &Path, ending: &str) -> PathBuf {
    let mut path = program.as_os_str().to_owned();
    path.push(ending);
    path.into()
}

pub fn dies_later(program: &Path, cx: &mut VisualTestContext) {
    wait_until(cx, "the program to run", |_| starts(program) == 1);
    time::hold(time::now() + TimeDelta::seconds(3));
    std::fs::write(beside(program, ".dies"), "").unwrap();
}

pub fn starts(program: &Path) -> usize {
    let told = std::fs::read_to_string(beside(program, ".starts"));
    told.unwrap_or_default().lines().count()
}

fn is_in_trouble(cockpit: &Entity<Cockpit>, id: SessionId, cx: &mut VisualTestContext) -> Cause {
    wait_until(cx, "the end to be told", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            let session = cockpit.state().session(id).unwrap();
            session.agent_status == AgentStatus::Failed
        })
    });
    cockpit.read_with(cx, |cockpit, _| {
        let trouble = cockpit.state().session(id).unwrap().trouble.clone();
        trouble.expect("a failed start has a reason").cause
    })
}

#[gpui_kit::test]
fn an_agent_that_died_before_it_said_a_word_is_started_once_more(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    let (cockpit, id) = begins(DIES_ONCE, &shell, folder.path(), cx);
    wait_until(cx, "the second start to speak", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    assert_eq!(starts(&folder.path().join("agent")), 2);
    cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.state().session(id).unwrap();
        assert_eq!(session.trouble, None, "nobody has to know");
        assert_ne!(session.agent_status, AgentStatus::Failed);
    });
}

#[gpui_kit::test]
fn an_agent_that_never_runs_is_not_started_a_third_time(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    let (cockpit, id) = begins(DIES_ALWAYS, &shell, folder.path(), cx);
    assert_eq!(is_in_trouble(&cockpit, id, cx), Cause::NotStarted);
    assert_eq!(starts(&folder.path().join("agent")), 2);
    open_session(&shell, cx, id);
    frame(cx);
    assert_eq!(headline(cx), "Claude Code did not start");
    cockpit.read_with(cx, |cockpit, _| {
        let trouble = cockpit.state().session(id).unwrap().trouble.clone();
        assert_eq!(trouble.unwrap().code.as_deref(), Some("signal 9"));
    });
}

#[gpui_kit::test]
fn an_agent_that_was_killed_after_it_spoke_is_not_started_again(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    let (cockpit, id) = begins(SPEAKS_AND_DIES, &shell, folder.path(), cx);
    let cause = is_in_trouble(&cockpit, id, cx);
    assert_eq!(cause, Cause::Killed { signal: Some(9) });
    assert_eq!(starts(&folder.path().join("agent")), 1);
}

#[gpui_kit::test]
fn an_agent_that_was_silent_for_long_and_killed_is_not_started_again(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    let (cockpit, id) = begins(DIES_ON_A_WORD, &shell, folder.path(), cx);
    dies_later(&folder.path().join("agent"), cx);
    assert_eq!(is_in_trouble(&cockpit, id, cx), Cause::NotStarted);
    assert_eq!(starts(&folder.path().join("agent")), 1);
}
