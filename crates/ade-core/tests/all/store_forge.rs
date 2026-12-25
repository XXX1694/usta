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
