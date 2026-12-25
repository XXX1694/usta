use ade_core::spending::whole;
use ade_core::{ProjectId, Spent, Store, TaskSession, time};
use chrono::TimeDelta;

fn session(project: ProjectId) -> TaskSession {
    let mut session = TaskSession::new("Coupons", "Add coupons", "/work/shop");
    session.project_id = Some(project);
    session.model = Some("Opus".to_owned());
    session
}

fn costs(store: &Store, session: &mut TaskSession, dollars: f64) {
    session.spent = Some(Spent {
        dollars,
        ..Spent::default()
    });
    store.upsert_session(session).unwrap();
}

#[test]
fn what_a_session_costs_is_kept_by_day_and_model() {
    let noon = time::now();
    time::hold(noon);
    let store = Store::open_in_memory().unwrap();
    let project = ProjectId::new();
    let mut one = session(project);
    costs(&store, &mut one, 1.0);
    costs(&store, &mut one, 1.5);
    costs(&store, &mut one, 1.5);
    one.model = Some("Sonnet".to_owned());
    costs(&store, &mut one, 1.75);

    let mut all = store.spending_of(7).unwrap();
    all.sort_by(|one, other| one.model.cmp(&other.model));
    let told: Vec<_> = all
        .iter()
        .map(|one| (one.model.as_deref(), one.dollars))
        .collect();
    assert_eq!(told, [(Some("Opus"), 1.5), (Some("Sonnet"), 0.25)]);
    assert!(all.iter().all(|one| one.project == Some(project)));

    time::hold(noon + TimeDelta::days(10));
    assert!(store.spending_of(7).unwrap().is_empty());
    costs(&store, &mut one, 2.75);
    assert_eq!(whole(&store.spending_of(7).unwrap()), 100);
    assert_eq!(whole(&store.spending_of(30).unwrap()), 275);
}

#[test]
fn a_session_from_before_is_not_counted_as_today() {
    let store = Store::open_in_memory().unwrap();
    let mut old = session(ProjectId::new());
    old.created_at -= TimeDelta::days(3);
    costs(&store, &mut old, 40.0);
    assert!(store.spending_of(30).unwrap().is_empty());
    costs(&store, &mut old, 40.5);
    assert_eq!(whole(&store.spending_of(30).unwrap()), 50);
}
