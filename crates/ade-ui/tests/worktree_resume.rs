#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};

use ade_core::{AgentKind, AgentStatus, PermissionMode, SessionId};
use ade_ui::Shell;
use ade_ui::cockpit::{SlotStart, Standing};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::repo::{commit_all, write};
use support::yard::{branch_of, desk};
use support::{cockpit, frame, open, wait_until};

fn quitting_agent(shell: &Entity<Shell>, folder: &Path, cx: &mut VisualTestContext) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;

    let script = folder.join("quitting-agent");
    let body = concat!(
        "#!/bin/sh\n",
        "printf '%s\\n' \"$*\" > \"$0.args\"\n",
        "pwd > \"$0.folder\"\n",
        "printf 'ready\\n'\n",
        "read line\n",
    );
    std::fs::write(&script, body).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let program = script.to_string_lossy().into_owned();
    cockpit(shell, cx).update(cx, |cockpit, cx| {
        cockpit
            .terminals()
            .update(cx, |terminals, _| terminals.set_shell(program));
    });
    script
}

fn noted(script: &Path, kind: &str) -> String {
    let mut path = script.to_path_buf().into_os_string();
    path.push(kind);
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .trim()
        .to_owned()
}

#[gpui_kit::test]
fn an_ended_session_resumes_in_its_worktree_until_another_session_takes_it(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let script = quitting_agent(&shell, &desk.repo.base, cx);
    let conversation = "6020c294-1a2b-4c3d-8e9f-001122334455";
    let start = |branch: &str, cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            desk.cockpit.update(cx, |cockpit, cx| {
                let wanted = SlotStart {
                    project: desk.project,
                    agent: AgentKind::Claude,
                    mode: PermissionMode::Default,
                    branch: branch.to_owned(),
                    setup: false,
                };
                cockpit.start_in_slot(wanted, window, cx)
            })
        })
    };
    let quit = |session: SessionId, cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            desk.cockpit
                .update(cx, |cockpit, cx| cockpit.open_terminal(window, cx));
            window.input("q", cx);
            window.press("enter", cx);
        });
        wait_until(cx, "the agent to quit", |cx| {
            desk.cockpit.read_with(cx, |cockpit, _| {
                cockpit.state().session(session).unwrap().agent_status == AgentStatus::Done
            })
        });
    };
    let running = |session: SessionId, cx: &mut VisualTestContext| {
        desk.cockpit.read_with(cx, |cockpit, cx| {
            cockpit
                .terminals()
                .read(cx)
                .running_agent(session, cx)
                .is_some()
        })
    };

    assert!(start("usta/long", cx));
    let (first, slot) = desk.started(None, cx);
    wait_until(cx, "the agent to start", |_| {
        !noted(&script, ".folder").is_empty()
    });
    assert_eq!(PathBuf::from(noted(&script, ".folder")), slot);
    write(&slot, "src/app.txt", "app, half done\n");
    commit_all(&slot, "half of the work");
    quit(first, cx);
    let mut known = desk.cockpit.read_with(cx, |cockpit, _| {
        cockpit.state().session(first).unwrap().as_ref().clone()
    });
    known.agent_session = Some(conversation.to_owned());
    known.touch();
    support::feed(
        &shell,
        cx,
        vec![ade_core::BusEvent::Session(std::sync::Arc::new(known))],
    );
    desk.cockpit
        .read_with(cx, |cockpit, cx| assert!(cockpit.can_resume(first, cx)));

    std::fs::remove_file(script.with_extension("folder")).ok();
    let resumed = cx.update(|window, cx| {
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.resume_session(first, window, cx))
    });
    assert!(resumed);
    wait_until(
        cx,
        "the conversation to be picked up in its worktree",
        |cx| running(first, cx) && noted(&script, ".args").ends_with(conversation),
    );
    assert_eq!(PathBuf::from(noted(&script, ".folder")), slot);
    assert_eq!(branch_of(&slot), "usta/long");

    quit(first, cx);
    assert!(
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.merge_slot(first, cx))
    );
    wait_until(cx, "the work to be merged", |cx| {
        frame(cx);
        desk.repo.read("src/app.txt") == "app, half done\n"
    });
    wait_until(cx, "the merge to be reported", |cx| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.git_note(first).is_some())
    });
    assert!(start("usta/other", cx));
    let (second, taken) = desk.started(Some(first), cx);
    assert_eq!(taken, slot);
    assert_eq!(branch_of(&slot), "usta/other");

    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_session(first, cx));
    frame(cx);
    desk.cockpit.read_with(cx, |cockpit, cx| {
        let left = cockpit.state().session(first).unwrap();
        assert!(cockpit.left_its_worktree(left));
        assert!(cockpit.git_of(left).is_none());
        assert!(!cockpit.can_resume(first, cx));
        assert_eq!(left.branch.as_deref(), Some("usta/long"));
        let holder = cockpit.state().session(second).unwrap();
        assert!(!cockpit.left_its_worktree(holder));
    });
    let resumed = cx.update(|window, cx| {
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.resume_session(first, window, cx))
    });
    assert!(!resumed);
    assert!(!running(first, cx));
    assert!(running(second, cx));

    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_session(second, cx));
    quit(second, cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_session(first, cx));
    wait_until(cx, "the worktree to be free again", |cx| {
        frame(cx);
        desk.cockpit.read_with(cx, |cockpit, cx| {
            let left = cockpit.state().session(first).unwrap();
            cockpit.slot_standing(left) == Some(Standing::Elsewhere)
                && cockpit.can_resume(first, cx)
        })
    });
    let resumed = cx.update(|window, cx| {
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.resume_session(first, window, cx))
    });
    assert!(resumed);
    wait_until(cx, "the first conversation to return", |cx| {
        running(first, cx)
    });
    assert_eq!(branch_of(&slot), "usta/long");
    desk.cockpit.read_with(cx, |cockpit, _| {
        let back = cockpit.state().session(first).unwrap();
        assert!(!cockpit.left_its_worktree(back));
    });
}

#[gpui_kit::test]
fn removing_unused_worktrees_while_a_session_resumes_leaves_its_worktree_alone(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let script = quitting_agent(&shell, &desk.repo.base, cx);
    let started = cx.update(|window, cx| {
        desk.cockpit.update(cx, |cockpit, cx| {
            let wanted = SlotStart {
                project: desk.project,
                agent: AgentKind::Claude,
                mode: PermissionMode::Default,
                branch: "usta/again".to_owned(),
                setup: false,
            };
            cockpit.start_in_slot(wanted, window, cx)
        })
    });
    assert!(started);
    let (session, slot) = desk.started(None, cx);
    wait_until(cx, "the agent to start", |_| {
        !noted(&script, ".folder").is_empty()
    });
    cx.update(|window, cx| {
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.open_terminal(window, cx));
        window.input("q", cx);
        window.press("enter", cx);
    });
    wait_until(cx, "the agent to quit", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit.state().session(session).unwrap().agent_status == AgentStatus::Done
        })
    });
    let mut known = desk.cockpit.read_with(cx, |cockpit, _| {
        cockpit.state().session(session).unwrap().as_ref().clone()
    });
    known.agent_session = Some("6020c294-1a2b-4c3d-8e9f-001122334455".to_owned());
    known.touch();
    support::feed(
        &shell,
        cx,
        vec![ade_core::BusEvent::Session(std::sync::Arc::new(known))],
    );
    std::fs::remove_file(script.with_extension("folder")).ok();

    let resumed = cx.update(|window, cx| {
        desk.cockpit.update(cx, |cockpit, cx| {
            let resumed = cockpit.resume_session(session, window, cx);
            cockpit.tidy_worktrees(desk.project, cx);
            resumed
        })
    });

    assert!(resumed);
    wait_until(cx, "the conversation to be picked up", |_| {
        !noted(&script, ".folder").is_empty()
    });
    frame(cx);
    assert!(slot.is_dir());
    assert_eq!(PathBuf::from(noted(&script, ".folder")), slot);
}
