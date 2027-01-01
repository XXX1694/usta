use ade_core::forge::{
    Followed, Gate, IssueId, IssueLink, Joins, Pr, PrStage, PrState, Repo, Review,
};
use ade_core::{Lack, Store, TaskSession, time};

fn seen() -> Followed {
    let id = Repo::at("git@github.com:harbor/app.git").unwrap().pr(42);
    let now = time::now();
    let pr = Pr {
        url: id.page(),
        title: "Uneven splits".to_owned(),
        state: PrState::Open,
        is_draft: false,
        head: "1a2b3c4".to_owned(),
        branch: "feature/splits".to_owned(),
        base: "main".to_owned(),
        from_a_fork: false,
        joins: Joins::Yes,
        gate: Gate::Open,
        held_by: None,
        review: Review::NotNeeded,
        asked_by: Vec::new(),
        checks: Vec::new(),
        open_threads: 0,
        closes: vec![12],
        merged_as: None,
        commits: Vec::new(),
        commit_count: 3,
        files: 8,
        added: 99,
        removed: 10,
        changed_at: now,
        id: id.clone(),
    };
    Followed {
        seen: Some(pr),
        read_at: Some(now),
        ..Followed::found(&id, "feature/splits")
    }
}

#[test]
fn the_last_sight_of_a_pr_is_there_after_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("usta.db");
    let session = TaskSession::new("Splits", "prompt", "/work");
    let followed = seen();
    {
        let store = Store::open(&path).unwrap();
        store.upsert_session(&session).unwrap();
        let without_an_answer = Followed {
            lack: Some(Lack::Offline),
            ..followed.clone()
        };
        store.keep_pr(session.id, &without_an_answer).unwrap();
    }
    let store = Store::open(&path).unwrap();
    assert_eq!(store.prs().unwrap()[&session.id], followed);
    store.forget_pr(session.id).unwrap();
    assert!(store.prs().unwrap().is_empty());
}

#[test]
fn a_pr_that_is_being_made_is_known_before_it_has_a_number() {
    let store = Store::open_in_memory().unwrap();
    let session = TaskSession::new("Splits", "prompt", "/work");
    store.upsert_session(&session).unwrap();
    let begun = Followed {
        number: None,
        stage: PrStage::Creating,
        seen: None,
        read_at: None,
        ..seen()
    };
    store.keep_pr(session.id, &begun).unwrap();
    let kept = store.prs().unwrap().remove(&session.id).unwrap();
    assert_eq!((kept.stage, kept.id()), (PrStage::Creating, None));
}

#[test]
fn a_deleted_session_takes_its_pr_along() {
    let store = Store::open_in_memory().unwrap();
    let session = TaskSession::new("Splits", "prompt", "/work");
    store.upsert_session(&session).unwrap();
    store.keep_pr(session.id, &seen()).unwrap();
    store.delete_session(session.id).unwrap();
    assert!(store.prs().unwrap().is_empty());
    store.keep_pr(session.id, &seen()).unwrap();
    let late = store.prs().unwrap();
    assert!(late.is_empty(), "a late write brings nothing back");
}

#[test]
fn a_session_remembers_its_issue_and_when_it_was_closed() {
    let store = Store::open_in_memory().unwrap();
    let session = TaskSession::new("Splits", "prompt", "/work");
    store.upsert_session(&session).unwrap();
    let repo = Repo::at("git@github.com:harbor/app.git");
    let open = IssueLink {
        id: IssueId::named("#12", repo.as_ref()).unwrap(),
        title: "Percent field accepts 120".to_owned(),
        closed_at: None,
        told_at: None,
    };
    store.keep_issue(session.id, &open).unwrap();
    assert_eq!(store.issues().unwrap()[&session.id], open);
    let closed = IssueLink {
        closed_at: Some(time::now()),
        ..open
    };
    store.keep_issue(session.id, &closed).unwrap();
    assert_eq!(store.issues().unwrap()[&session.id], closed);
    store.delete_session(session.id).unwrap();
    assert!(store.issues().unwrap().is_empty());
}

const SCHEMA_OF_0_14_0: u32 = 22;
const READ_BY_0_14_0: &str =
    "SELECT session_id, kind, domain, path, number, title, closed_at FROM issue_links";
const WRITTEN_BY_0_14_0: &str = "INSERT INTO issue_links \
     (session_id, kind, domain, path, number, title, closed_at) \
     VALUES (?1, 'github', 'github.com', 'harbor/app', 12, 'Percent', NULL) \
     ON CONFLICT (session_id) DO UPDATE SET kind = excluded.kind, \
     domain = excluded.domain, path = excluded.path, number = excluded.number, \
     title = excluded.title, closed_at = excluded.closed_at";

#[derive(serde::Deserialize)]
struct LinkBefore {
    id: IssueId,
    title: String,
    closed_at: Option<chrono::DateTime<chrono::Utc>>,
}

fn told_rows(file: &std::path::Path) -> i64 {
    let beside = rusqlite::Connection::open(file).unwrap();
    beside
        .query_row("SELECT COUNT(*) FROM issue_told", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn a_comment_that_went_is_remembered_after_a_restart_and_0_14_0_still_opens_the_file() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let session = TaskSession::new("Splits", "prompt", "/work");
    let repo = Repo::at("git@github.com:harbor/app.git");
    let open = IssueLink {
        id: IssueId::named("#12", repo.as_ref()).unwrap(),
        title: "Percent".to_owned(),
        closed_at: None,
        told_at: None,
    };
    let at = time::now();
    let earlier = at - chrono::Duration::hours(3);
    let told = IssueLink {
        told_at: Some(at),
        ..open.clone()
    };
    {
        let store = Store::open(&file).unwrap();
        store.upsert_session(&session).unwrap();
        store.keep_issue(session.id, &open).unwrap();
        store.keep_issue(session.id, &told).unwrap();
    }
    let store = Store::open(&file).unwrap();
    assert_eq!(
        store.issues().unwrap()[&session.id],
        told,
        "after a restart"
    );
    store.keep_issue(session.id, &open).unwrap();
    let after_an_earlier = IssueLink {
        told_at: Some(earlier),
        ..open.clone()
    };
    store.keep_issue(session.id, &after_an_earlier).unwrap();
    let kept = store.issues().unwrap();
    assert_eq!(
        kept[&session.id], told,
        "a writer that knows less takes nothing away"
    );
    drop(store);

    let before = rusqlite::Connection::open(&file).unwrap();
    let version: u32 = before
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, SCHEMA_OF_0_14_0, "0.14.0 opens this file");
    let columns: Vec<String> = before
        .prepare("SELECT name FROM pragma_table_info('issue_links')")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(columns.len(), 7, "{columns:?}");
    let written = before.execute(WRITTEN_BY_0_14_0, [session.id.to_string()]);
    assert_eq!(written.unwrap(), 1);
    let read: Vec<String> = before
        .prepare(READ_BY_0_14_0)
        .unwrap()
        .query_map([], |row| row.get(5))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(read, ["Percent"]);
    drop(before);
    let heard: LinkBefore = serde_json::from_value(serde_json::to_value(&told).unwrap()).unwrap();
    assert_eq!(
        (heard.id, heard.title, heard.closed_at),
        (open.id.clone(), open.title.clone(), None)
    );
    let unsaid = serde_json::to_value(&open).unwrap();
    assert_eq!(
        unsaid.get("told_at"),
        None,
        "a link says it only when it has it"
    );
    let from_0_14_0: IssueLink = serde_json::from_value(unsaid).unwrap();
    assert_eq!(from_0_14_0, open);

    let store = Store::open(&file).unwrap();
    assert_eq!(
        store.issues().unwrap()[&session.id],
        told,
        "0.14.0 wrote and it stays"
    );
    let another = IssueLink {
        id: IssueId::named("#13", repo.as_ref()).unwrap(),
        ..open.clone()
    };
    store.keep_issue(session.id, &another).unwrap();
    assert_eq!(
        store.issues().unwrap()[&session.id],
        another,
        "nobody told issue 13"
    );
    store.keep_issue(session.id, &told).unwrap();
    assert_eq!(told_rows(&file), 1);
    store.delete_session(session.id).unwrap();
    assert!(store.issues().unwrap().is_empty());
    assert_eq!(told_rows(&file), 0);
    store.keep_issue(session.id, &told).unwrap();
    assert_eq!(told_rows(&file), 0, "a late write brings nothing back");
}

#[test]
fn a_project_that_is_removed_takes_what_its_issues_were_told() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = Store::open(&file).unwrap();
    let project = ade_core::Project::new("harbor", "/work/harbor");
    store.upsert_project(&project).unwrap();
    let mut session = TaskSession::new("Splits", "prompt", "/work/harbor");
    session.project_id = Some(project.id);
    store.upsert_session(&session).unwrap();
    let repo = Repo::at("git@github.com:harbor/app.git");
    let told = IssueLink {
        id: IssueId::named("#12", repo.as_ref()).unwrap(),
        title: "Percent".to_owned(),
        closed_at: None,
        told_at: Some(time::now()),
    };
    store.keep_issue(session.id, &told).unwrap();
    assert_eq!(told_rows(&file), 1);
    store
        .record(&[ade_core::BusEvent::ProjectRemoved(project.id)])
        .unwrap();
    assert_eq!(told_rows(&file), 0);
}
