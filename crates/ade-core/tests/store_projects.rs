#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use ade_core::{
    ActivityItem, BusEvent, Project, ProjectId, Stage, Store, TaskSession, TraceEvent, TraceKind,
    reordered,
};
use chrono::{DateTime, Utc};

fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_800_000_000 + seconds, 0).unwrap()
}

fn project(name: &str, created: i64) -> Project {
    Project::new(name, format!("/work/{name}")).with_timestamps(at(created), at(created))
}

fn names(projects: &[Project]) -> Vec<&str> {
    projects
        .iter()
        .map(|project| project.name.as_str())
        .collect()
}

fn apply(projects: &mut Vec<Project>, changed: Vec<Project>) {
    for change in changed {
        match projects.iter_mut().find(|known| known.id == change.id) {
            Some(known) => *known = change,
            None => projects.push(change),
        }
    }
    projects.sort_by_key(|project| (project.position, project.created_at, project.id));
}

#[test]
fn projects_are_listed_by_position_then_by_age() {
    let store = Store::open_in_memory().unwrap();
    let harbor = project("harbor_app", 0);
    let atlas = project("atlas-web", 5);
    let ledger = project("ledger-api", 9).with_position(0);
    for item in [&ledger, &atlas, &harbor] {
        store.upsert_project(item).unwrap();
    }
    assert_eq!(
        names(&store.projects().unwrap()),
        ["harbor_app", "atlas-web", "ledger-api"]
    );

    store
        .upsert_project(&harbor.clone().with_position(2))
        .unwrap();
    store
        .upsert_project(&atlas.clone().with_position(1))
        .unwrap();
    let listed = store.projects().unwrap();
    assert_eq!(names(&listed), ["ledger-api", "atlas-web", "harbor_app"]);
    assert_eq!(listed[2].position, 2);
}

#[test]
fn moving_a_project_renumbers_only_what_changed() {
    let mut projects = vec![
        project("harbor_app", 0),
        project("atlas-web", 5),
        project("ledger-api", 9),
    ];
    let ledger = projects[2].id;

    let first_move = reordered(&projects, ledger, 0);
    assert_eq!(first_move.len(), 2);
    apply(&mut projects, first_move);
    assert_eq!(names(&projects), ["ledger-api", "harbor_app", "atlas-web"]);
    assert_eq!(
        projects.iter().map(|p| p.position).collect::<Vec<_>>(),
        [0, 1, 2]
    );

    let second_move = reordered(&projects, ledger, 1);
    assert_eq!(names(&second_move), ["harbor_app", "ledger-api"]);
    apply(&mut projects, second_move);
    assert_eq!(names(&projects), ["harbor_app", "ledger-api", "atlas-web"]);

    assert!(reordered(&projects, ledger, 1).is_empty());
    let to_the_end = reordered(&projects, ledger, 99);
    apply(&mut projects, to_the_end);
    assert_eq!(names(&projects), ["harbor_app", "atlas-web", "ledger-api"]);
    assert!(reordered(&projects, ProjectId::new(), 0).is_empty());
}

#[test]
fn removing_a_project_takes_its_sessions_and_their_history_with_it() {
    let store = Store::open_in_memory().unwrap();
    let harbor = project("harbor_app", 0);
    let atlas = project("atlas-web", 5);
    let gone =
        TaskSession::new("Biometric unlock", "prompt", "/work/harbor_app").with_project(harbor.id);
    let kept =
        TaskSession::new("Sticky header", "prompt", "/work/atlas-web").with_project(atlas.id);
    let trace = |session: &TaskSession| {
        TraceEvent::new(
            session.id,
            Stage::Direct,
            "claude",
            TraceKind::Message,
            "note",
        )
    };
    store
        .record(&[
            BusEvent::Project(Arc::new(harbor.clone())),
            BusEvent::Project(Arc::new(atlas.clone())),
            BusEvent::Session(Arc::new(gone.clone())),
            BusEvent::Session(Arc::new(kept.clone())),
            BusEvent::Trace(Arc::new(trace(&gone))),
            BusEvent::Trace(Arc::new(trace(&kept))),
            BusEvent::Activity(Arc::new(ActivityItem::new(gone.id, "Planner", "planned"))),
        ])
        .unwrap();

    store
        .record(&[BusEvent::ProjectRemoved(harbor.id)])
        .unwrap();

    assert_eq!(store.projects().unwrap(), vec![atlas.clone()]);
    assert_eq!(store.project(harbor.id).unwrap(), None);
    assert_eq!(store.session(gone.id).unwrap(), None);
    assert_eq!(store.trace_event_count(gone.id).unwrap(), 0);
    assert!(store.activities(gone.id).unwrap().is_empty());
    assert_eq!(store.session(kept.id).unwrap(), Some(kept.clone()));
    assert_eq!(store.trace_event_count(kept.id).unwrap(), 1);

    store.remove_project(atlas.id).unwrap();
    store.remove_project(atlas.id).unwrap();
    assert!(store.projects().unwrap().is_empty());
    assert!(store.sessions().unwrap().is_empty());
}

#[test]
fn projects_and_their_order_survive_a_restart() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("usta.db");
    let harbor = project("harbor_app", 0)
        .with_stack("Flutter")
        .with_position(1);
    let atlas = project("atlas-web", 5).with_position(0);
    {
        let store = Store::open(&path).unwrap();
        store.upsert_project(&harbor).unwrap();
        store.upsert_project(&atlas).unwrap();
        assert_eq!(store.schema_version().unwrap(), 9);
    }

    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.projects().unwrap(), vec![atlas, harbor]);
}

#[test]
fn sessions_follow_a_project_to_its_new_folder_and_worktrees_stay_where_they_are() {
    let store = Store::open_in_memory().unwrap();
    let harbor = project("harbor_app", 0);
    store.upsert_project(&harbor).unwrap();
    let in_folder =
        TaskSession::new("In the folder", "Go", "/work/harbor_app").with_project(harbor.id);
    let in_worktree =
        TaskSession::new("In a worktree", "Go", "/slots/harbor-1").with_project(harbor.id);
    let stranger = TaskSession::new("Of nobody", "Go", "/work/harbor_app");
    for session in [&in_folder, &in_worktree, &stranger] {
        store.upsert_session(session).unwrap();
    }

    let moved = store
        .rehouse_sessions(harbor.id, &harbor.root, "/elsewhere/harbor".as_ref(), &[])
        .unwrap();

    assert_eq!(moved, 1);
    let root = |id| store.session(id).unwrap().unwrap().project_root;
    assert_eq!(
        root(in_folder.id),
        std::path::Path::new("/elsewhere/harbor")
    );
    assert_eq!(
        root(in_worktree.id),
        std::path::Path::new("/slots/harbor-1")
    );
    assert_eq!(root(stranger.id), std::path::Path::new("/work/harbor_app"));
}
