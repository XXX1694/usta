use ade_core::{
    BusEvent, Project, ProjectId, Store, TaskSession, TraceEvent, TraceKind, TracePayload, time,
};
use chrono::TimeDelta;

fn session_in(project: ProjectId) -> TaskSession {
    let mut session = TaskSession::new("Totals", "prompt", "/work");
    session.project_id = Some(project);
    session
}

fn ran(session: &TaskSession, command: &str) -> TraceEvent {
    TraceEvent::new(
        session.id,
        session.stage,
        "claude",
        TraceKind::Command,
        command,
    )
    .with_payload(TracePayload::Command {
        command: command.to_owned(),
        exit_code: None,
        output: "[main 1b00913] words".to_owned(),
    })
    .finished()
}

#[test]
fn commits_and_git_commands_are_found_by_their_project() {
    let store = Store::open_in_memory().unwrap();
    let (here, there) = (
        Project::new("here", "/work"),
        Project::new("there", "/other"),
    );
    let (mine, other) = (session_in(here.id), session_in(there.id));
    for project in [&here, &there] {
        store
            .record(&[BusEvent::Project(std::sync::Arc::new(project.clone()))])
            .unwrap();
    }
    for session in [&mine, &other] {
        store.upsert_session(session).unwrap();
        store
            .upsert_trace_event(&ran(session, "git commit -m words"))
            .unwrap();
        store
            .upsert_trace_event(&ran(session, "git status"))
            .unwrap();
        store
            .upsert_trace_event(&ran(session, "cargo test"))
            .unwrap();
        store
            .keep_commit(session.id, &format!("hash-{}", session.id))
            .unwrap();
    }
    let commands = store.git_commands(here.id).unwrap();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].session, mine.id);
    assert_eq!(commands[0].command, "git commit -m words");
    assert_eq!(
        store.commits_made(here.id).unwrap(),
        [(format!("hash-{}", mine.id), mine.id)]
    );

    store.delete_session(mine.id).unwrap();
    store.keep_commit(mine.id, "late").unwrap();
    assert!(store.git_commands(here.id).unwrap().is_empty());
    assert!(store.commits_made(here.id).unwrap().is_empty());
    assert_eq!(store.commits_made(there.id).unwrap().len(), 1);
}

#[test]
fn the_last_edit_of_every_file_is_known_by_its_session() {
    let store = Store::open_in_memory().unwrap();
    let project = Project::new("here", "/work");
    let (mine, other) = (session_in(project.id), session_in(project.id));
    let begun = time::now();
    let at = |minutes: i64| begun + TimeDelta::minutes(minutes);
    for (session, path, minutes) in [
        (&mine, "/work/menu.js", 1),
        (&mine, "/work/cart.js", 2),
        (&mine, "/work/menu.js", 3),
        (&other, "/work/menu.js", 9),
    ] {
        let edit = TraceEvent::new(
            session.id,
            session.stage,
            "claude",
            TraceKind::FileEdit,
            path,
        );
        let edit = edit.with_payload(TracePayload::FileEdit {
            path: path.to_owned(),
            added: 1,
            removed: 0,
            diff: "+one".to_owned(),
        });
        let edit = edit.with_timestamps(at(minutes), Some(at(minutes)));
        store.upsert_trace_event(&edit).unwrap();
    }
    store.upsert_trace_event(&ran(&mine, "cargo test")).unwrap();
    let edits = store.last_edits(mine.id).unwrap();
    assert_eq!(edits.len(), 2);
    for (path, minutes) in [("/work/menu.js", 3), ("/work/cart.js", 2)] {
        let known = edits[path].timestamp_millis();
        assert_eq!(known, at(minutes).timestamp_millis(), "{path}");
    }
}
