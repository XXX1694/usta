use crate::store::Store;
use crate::week::WeekAsk;

fn waits_for_another_writer(store: &Store) -> i64 {
    let connection = store.lock().unwrap();
    let asked = connection.pragma_query_value(None, "busy_timeout", |row| row.get(0));
    asked.unwrap()
}

#[test]
fn a_forgetting_leaves_the_history_as_patient_with_another_writer_as_it_was() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    let usual = waits_for_another_writer(&store);
    assert!(usual > 0, "a write waits for another writer: {usual} ms");

    store.keeps_of_the_week(&WeekAsk::ForgetAnswers).unwrap();

    let after = waits_for_another_writer(&store);
    assert_eq!(after, usual, "milliseconds a write waits afterwards");
}
