use std::sync::Arc;

use crate::support::repo::Repo;
use crate::support::scripted::{
    AGENT_SESSION, ScriptedAgent, Task, macos_has_looked_at, scripted_agent,
};
use crate::support::settings::{choose, click, typed};
use crate::support::wakeups::{UNTIL_IT_STANDS, let_cards_rest, pass};
use crate::support::{
    self, cockpit, frame, later, open_on, open_session, use_plain_shell, wait_until,
};
use ade_bridge::{Bridge, Forwarder, Health, Installer};
use ade_core::{
    AgentStatus, EventBus, EventId, PermissionDecision, PermissionMode, Project, ProjectId,
    SessionId, TimelineItem, TracePayload,
};
use ade_ui::cockpit::{Choices, Cockpit, PanelTab};
use ade_ui::storage::Stored;
use ade_ui::{Shell, ids, storage};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

const FILE: &str = "src/notes.txt";
const BEFORE: &str = "line 1\nline 2\nline 3\n";
const AFTER: &str = "the first note\nline 2\nline 3\n";
const PROMPT: &str = "reword the first note";
const ANSWER: &str = "Reworded the first note.";
const MESSAGE: &str = "Reword the first note";

fn waiting_card(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    cx: &mut VisualTestContext,
) -> Option<EventId> {
    cockpit.read_with(cx, |cockpit, _| {
        match cockpit.state().timeline(session)?.awaiting_user()? {
            TimelineItem::Permission(card) => Some(card.id),
            _ => None,
        }
    })
}

fn status(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    cx: &mut VisualTestContext,
) -> Option<AgentStatus> {
    cockpit.read_with(cx, |cockpit, _| {
        Some(cockpit.state().session(session)?.agent_status)
    })
}

fn changed(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    cx: &mut VisualTestContext,
) -> Vec<(String, bool)> {
    cockpit.read_with(cx, |cockpit, _| {
        let Some(view) = cockpit
            .state()
            .session(session)
            .and_then(|session| cockpit.git_of(session))
        else {
            return Vec::new();
        };
        view.files
            .iter()
            .map(|file| (file.path.clone(), file.staged))
            .collect()
    })
}

fn story(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    cx: &mut VisualTestContext,
) -> (bool, Option<PermissionDecision>, Vec<String>, bool) {
    cockpit.read_with(cx, |cockpit, _| {
        let timeline = cockpit.state().timeline(session).unwrap();
        let prompted = timeline.items().iter().any(|item| match item {
            TimelineItem::Prompt(prompt) => prompt.summary.contains(PROMPT),
            _ => false,
        });
        let decided = timeline.items().iter().find_map(|item| match item {
            TimelineItem::Permission(card) => match &card.payload {
                TracePayload::Permission { decision, .. } => *decision,
                _ => None,
            },
            _ => None,
        });
        let edited = timeline
            .file_changes()
            .into_iter()
            .map(|change| change.path)
            .collect();
        (
            prompted,
            decided,
            edited,
            timeline.awaiting_user().is_some(),
        )
    })
}

struct Places {
    runtime: tokio::runtime::Runtime,
    home: tempfile::TempDir,
    stage: tempfile::TempDir,
    repo: Repo,
}

impl Places {
    fn new() -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let repo = Repo::new();
        repo.write(FILE, BEFORE);
        repo.commit_all("notes");
        Self {
            runtime,
            home: tempfile::tempdir().unwrap(),
            stage: tempfile::tempdir().unwrap(),
            repo,
        }
    }

    fn data(&self) -> std::path::PathBuf {
        self.home.path().join("usta.db")
    }

    fn edited_file(&self) -> String {
        self.repo.root.join(FILE).to_string_lossy().into_owned()
    }

    fn agent(&self) -> ScriptedAgent {
        scripted_agent(
            self.home.path(),
            self.stage.path(),
            &Task {
                root: &self.repo.root,
                file: FILE,
                before: BEFORE,
                after: AFTER,
                first_line: ("line 1", "the first note"),
                prompt: PROMPT,
                answer: ANSWER,
            },
        )
    }
}

struct Run {
    cockpit: Entity<Cockpit>,
    project: ProjectId,
    session: SessionId,
    agent: ScriptedAgent,
    stored: Stored,
    bridge: Bridge,
}

fn asked_before_the_edit(
    places: &Places,
    shell: &Entity<Shell>,
    bus: &EventBus,
    cx: &mut VisualTestContext,
) -> (Run, EventId) {
    let agent = places.agent();
    let runtime = &places.runtime;
    let stored = runtime
        .block_on(storage::start(runtime.handle(), bus.clone(), places.data()))
        .unwrap()
        .unwrap();
    let bridge = runtime
        .block_on(Bridge::start_with(
            places.home.path(),
            bus.clone(),
            "/bin/sh",
        ))
        .unwrap();
    macos_has_looked_at(&bridge.forwarder().script);
    use_plain_shell(shell, cx);
    let cockpit = cockpit(shell, cx);
    let installer = Installer::new(Forwarder::at(places.home.path()));
    let (project, session) = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            cockpit.use_store(Arc::clone(&stored.store), cx);
            cockpit.use_hooks(installer, cx);
            cockpit.terminals().update(cx, |terminals, _| {
                terminals.set_shell(agent.program.clone())
            });
            let harbor = Project::new("harbor_app", &places.repo.root);
            let project = cockpit.register_project(harbor, cx);
            let session = cockpit
                .start_session(
                    project,
                    Choices::default().with_mode(PermissionMode::Default),
                    window,
                    cx,
                )
                .expect("the project exists, so the session starts");
            (project, session)
        })
    });
    wait_until(cx, "the hooks to be installed", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit.hook_health(project) == Some(Health::Installed)
        })
    });
    let hooks = std::fs::read_to_string(Installer::settings_path(&places.repo.root)).unwrap();
    let called = Forwarder::at(places.home.path()).script;
    assert!(hooks.contains(&*called.to_string_lossy()), "{hooks}");

    wait_until(cx, "the agent to be heard through its hooks", |cx| {
        cockpit.read_with(cx, |cockpit, cx| cockpit.can_send(cx))
    });
    cockpit.read_with(cx, |cockpit, _| {
        let known = cockpit.state().session(session).unwrap();
        assert_eq!(known.agent_session.as_deref(), Some(AGENT_SESSION));
    });
    frame(cx);
    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input(PROMPT, cx);
        window.press("enter", cx);
    });
    wait_until(cx, "the agent to ask before it edits", |cx| {
        later(cx);
        waiting_card(&cockpit, session, cx).is_some()
    });
    let card = waiting_card(&cockpit, session, cx).unwrap();
    assert_eq!(agent.heard(), PROMPT);
    assert_eq!(
        places.repo.read(FILE),
        BEFORE,
        "nothing is edited before the answer"
    );
    assert_eq!(status(&cockpit, session, cx), Some(AgentStatus::NeedsYou));
    wait_until(cx, "the card to fade in", |cx| {
        later(cx);
        frame(cx);
        cx.update(|window, _| {
            let card = window.try_find(ids::permission_card(card));
            card.is_some_and(|card| card.visible())
        })
    });
    let run = Run {
        cockpit,
        project,
        session,
        agent,
        stored,
        bridge,
    };
    (run, card)
}

#[gpui_kit::test]
fn a_task_goes_from_a_prompt_to_a_commit_and_is_there_after_a_restart(
    cx: &mut TestAppContext,
    again: &mut TestAppContext,
) {
    let places = Places::new();
    let (repo, edited_file) = (&places.repo, places.edited_file());
    let bus = EventBus::new(1024);
    let (shell, cx) = open_on(cx, &bus);
    let (run, card) = asked_before_the_edit(&places, &shell, &bus, cx);
    let (cockpit, session) = (run.cockpit.clone(), run.session);
    let_cards_rest(cx);
    cx.update(|window, cx| window.click(ids::permission_action(card, "allow"), cx));

    wait_until(cx, "the agent to finish its turn", |cx| {
        let (_, _, edited, waiting) = story(&cockpit, session, cx);
        !waiting
            && edited == [edited_file.clone()]
            && status(&cockpit, session, cx) == Some(AgentStatus::ReadyForReview)
    });
    assert!(
        run.agent.was_told().contains("\"allow\""),
        "{}",
        run.agent.was_told()
    );
    assert_eq!(repo.read(FILE), AFTER);
    let told = (
        true,
        Some(PermissionDecision::AllowOnce),
        vec![edited_file.clone()],
        false,
    );
    assert_eq!(story(&cockpit, session, cx), told);

    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    wait_until(cx, "the edit to be read from git", |cx| {
        changed(&cockpit, session, cx) == [(FILE.to_owned(), false)]
    });
    pass(UNTIL_IT_STANDS, cx);
    choose(ids::changed_file_menu(FILE), 2, cx);
    wait_until(cx, "the file to be staged", |cx| {
        changed(&cockpit, session, cx) == [(FILE.to_owned(), true)]
    });
    typed(ids::CHANGES_MESSAGE, MESSAGE, cx);
    click(ids::CHANGES_COMMIT, cx);
    wait_until(cx, "the commit to be made", |cx| {
        changed(&cockpit, session, cx).is_empty()
            && repo.git(&["log", "-1", "--format=%s"]) == MESSAGE
    });
    assert_eq!(repo.git(&["show", &format!("HEAD:{FILE}")]), AFTER.trim());
    assert_eq!(repo.git(&["status", "--porcelain"]), "");

    assert!(places.runtime.block_on(run.stored.recorder.flush()));
    let project = run.project;
    drop(run);

    let second = EventBus::new(1024);
    let (shell, again) = open_on(again, &second);
    let runtime = &places.runtime;
    let restored = runtime
        .block_on(storage::start(
            runtime.handle(),
            second.clone(),
            places.data(),
        ))
        .unwrap()
        .unwrap();
    let cockpit = support::cockpit(&shell, again);
    cockpit.update(again, |cockpit, cx| {
        cockpit.use_store(Arc::clone(&restored.store), cx)
    });
    wait_until(again, "the session to come back", |cx| {
        status(&cockpit, session, cx).is_some()
    });
    open_session(&shell, again, session);
    later(again);
    frame(again);
    cockpit.read_with(again, |cockpit, _| {
        let known = cockpit.state().session(session).unwrap();
        assert_eq!(known.project_id, Some(project));
        assert_eq!(known.agent_session.as_deref(), Some(AGENT_SESSION));
        assert!(!known.is_active(), "{:?}", known.agent_status);
    });
    assert_eq!(story(&cockpit, session, again), told);
    again.update(|window, _| {
        assert!(window.find(ids::permission_card(card)).visible());
        assert!(
            window
                .try_find(ids::permission_action(card, "allow"))
                .is_none()
        );
    });
}

#[gpui_kit::test]
fn a_denied_edit_never_reaches_the_file(cx: &mut TestAppContext) {
    let places = Places::new();
    let bus = EventBus::new(1024);
    let (shell, cx) = open_on(cx, &bus);
    let (run, card) = asked_before_the_edit(&places, &shell, &bus, cx);
    let (cockpit, session) = (run.cockpit.clone(), run.session);
    let_cards_rest(cx);
    cx.update(|window, cx| window.click(ids::permission_action(card, "deny"), cx));

    wait_until(cx, "the agent to end its turn", |cx| {
        !run.agent.was_told().is_empty() && status(&cockpit, session, cx) == Some(AgentStatus::Idle)
    });
    assert!(
        run.agent.was_told().contains("\"deny\""),
        "{}",
        run.agent.was_told()
    );
    assert_eq!(places.repo.read(FILE), BEFORE);
    assert_eq!(places.repo.git(&["status", "--porcelain"]), "");
    assert_eq!(
        story(&cockpit, session, cx),
        (true, Some(PermissionDecision::Deny), Vec::new(), false)
    );
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    wait_until(cx, "the repository to be read", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .state()
                .session(session)
                .is_some_and(|session| cockpit.git_of(session).is_some())
        })
    });
    assert!(changed(&cockpit, session, cx).is_empty());
    drop(run.bridge);
}
