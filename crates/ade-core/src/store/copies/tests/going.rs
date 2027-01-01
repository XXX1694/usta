use super::*;
use crate::bus::BusEvent;
use crate::ids::{ProjectId, SessionId};

fn a_copy(file: &Path, schema: u32, days: i64) -> PathBuf {
    let taken_at = crate::time::now() - TimeDelta::days(days);
    let copy = folder_of(file).join(Named::called(file, schema, taken_at));
    fs::create_dir_all(folder_of(file)).unwrap();
    fs::write(&copy, "talks").unwrap();
    copy
}

fn a_store(file: &Path) -> Store {
    crate::time::hold(crate::time::now());
    Store::open(file).unwrap()
}

#[test]
fn a_copy_stays_for_thirty_days_and_no_longer() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = a_store(&file);
    let newer = a_copy(&file, 9, 3);
    let older = a_copy(&file, 7, 30);
    let gone = a_copy(&file, 6, 31);
    let of_the_person = folder_of(&file).join("usta-before-20200101-1815.db");
    fs::write(&of_the_person, "mine").unwrap();

    store.forget_old_copies().unwrap();

    assert_eq!(copies(&file), [newer.clone(), older]);
    assert!(!gone.exists() && of_the_person.exists());

    crate::time::hold(crate::time::now() + TimeDelta::days(28));
    store.forget_old_copies().unwrap();
    assert!(copies(&file).is_empty(), "the last one goes too: {newer:?}");
}

#[test]
fn a_deleted_talk_leaves_every_copy_but_the_way_back() {
    let deletes: [fn(&Store); 4] = [
        |store| store.delete_session(SessionId::new()).unwrap(),
        |store| store.remove_project(ProjectId::new()).unwrap(),
        |store| {
            let gone = BusEvent::SessionDeleted(SessionId::new());
            store.record(&[gone]).unwrap();
        },
        |store| {
            let gone = BusEvent::ProjectRemoved(ProjectId::new());
            store.record(&[gone]).unwrap();
        },
    ];
    for deletes in deletes {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("usta.db");
        let store = a_store(&file);
        let way_back = a_copy(&file, 9, 1);
        let others = [a_copy(&file, 9, 2), a_copy(&file, 7, 12)];
        let half = with(&others[0], UNFINISHED);
        fs::write(&half, "half of the talks").unwrap();

        deletes(&store);

        assert_eq!(copies(&file), [way_back]);
        assert!(!half.exists());
    }
}

fn a_way_back_of(store: &Store, file: &Path) -> PathBuf {
    let taken_at = crate::time::now() - TimeDelta::days(1);
    let name = Named::called(file, supported_version() - 1, taken_at);
    let copy = folder_of(file).join(name);
    fs::create_dir_all(folder_of(file)).unwrap();
    write(&store.lock().unwrap(), &copy).unwrap();
    copy
}

fn holds(file: &Path, words: &str) -> bool {
    let written = fs::read(file).unwrap();
    let mut parts = written.windows(words.len());
    parts.any(|part| part == words.as_bytes())
}

fn kept_in(copy: &Path, rows: &str) -> Vec<String> {
    let connection = Connection::open(copy).unwrap();
    let mut asked = connection.prepare(rows).unwrap();
    let told = asked.query_map([], |row| row.get(0)).unwrap();
    told.map(Result::unwrap).collect()
}

#[test]
fn what_is_kept_of_a_week_leaves_the_copies_alone_and_a_forgetting_takes_all_but_the_way_back() {
    use crate::week::{Opened, Week, WeekAsk};
    let at = crate::time::now();
    let week = Week::of(at, &Utc);
    let words = "The panel jumped".into();
    let opened = Opened::Editor;
    let kept = [
        WeekAsk::Opened { week, opened },
        WeekAsk::Answered { at, words },
        WeekAsk::PutOff { at },
        WeekAsk::Began { at },
    ];
    let forgotten = [
        WeekAsk::ForgetOpened,
        WeekAsk::ForgetAnswer { at },
        WeekAsk::ForgetAnswers,
    ];
    let asks = kept.iter().chain(&forgotten);
    for (ask, forgets) in asks.zip([false, false, false, false, true, true, true]) {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("usta.db");
        let store = a_store(&file);
        let way_back = a_way_back_of(&store, &file);
        let other = a_copy(&file, 9, 2);

        store.keeps_of_the_week(ask).unwrap();

        let left = match forgets {
            true => vec![way_back],
            false => vec![way_back, other],
        };
        assert_eq!(copies(&file), left, "{ask:?}");
    }
}

#[test]
fn what_is_forgotten_of_a_week_leaves_the_way_back_too_and_the_talks_stay_in_it() {
    use crate::week::{Opened, Week, WeekAsk};
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = a_store(&file);
    let now = crate::time::now();
    let (first, second) = (now - TimeDelta::days(7), now);
    let (gone, stays) = ("The panel jumped at every tab", "Nothing this week");
    let talk = crate::session::TaskSession::new("Totals", "", "/work/harbor");
    store.upsert_session(&talk).unwrap();
    for (at, words) in [(first, gone), (second, stays)] {
        let words = words.into();
        let answered = WeekAsk::Answered { at, words };
        store.keeps_of_the_week(&answered).unwrap();
    }
    let week = Week::of(now, &Utc);
    let opened = Opened::Editor;
    let counted = WeekAsk::Opened { week, opened };
    store.keeps_of_the_week(&counted).unwrap();
    let way_back = a_way_back_of(&store, &file);
    assert!(holds(&way_back, gone) && holds(&way_back, stays));
    let answers = |copy: &Path| kept_in(copy, "SELECT words FROM week_answers");
    let numbers = |copy: &Path| kept_in(copy, "SELECT what FROM week_opens");

    let one = WeekAsk::ForgetAnswer { at: first };
    store.keeps_of_the_week(&one).unwrap();
    assert_eq!(copies(&file), std::slice::from_ref(&way_back));
    assert_eq!(answers(&way_back), [stays]);
    assert!(!holds(&way_back, gone) && holds(&way_back, stays));

    store.keeps_of_the_week(&WeekAsk::ForgetAnswers).unwrap();
    assert!(answers(&way_back).is_empty() && !holds(&way_back, stays));
    assert_eq!(numbers(&way_back), ["editor"]);

    store.keeps_of_the_week(&WeekAsk::ForgetOpened).unwrap();
    assert!(numbers(&way_back).is_empty());
    assert_eq!(
        titles(&way_back),
        ["Totals"],
        "it is the way back as before"
    );
    let beside = fs::read_dir(folder_of(&file)).unwrap().count();
    assert_eq!(beside, 1, "nothing is left beside the copy");
}

#[test]
fn a_way_back_that_cannot_forget_a_week_leaves_with_the_forgetting() {
    use crate::week::WeekAsk;
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = a_store(&file);
    let unread = a_copy(&file, supported_version() - 1, 1);
    let began = WeekAsk::Began {
        at: crate::time::now(),
    };
    store.keeps_of_the_week(&began).unwrap();
    assert_eq!(copies(&file), [unread], "nothing was forgotten");
    store.keeps_of_the_week(&WeekAsk::ForgetAnswers).unwrap();
    assert!(copies(&file).is_empty(), "nobody can say what it holds");
}

#[test]
fn an_old_way_back_goes_with_the_deleted_talk() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = a_store(&file);
    a_copy(&file, 9, 31);
    a_copy(&file, 7, 40);
    store.delete_session(SessionId::new()).unwrap();
    assert!(copies(&file).is_empty());
}

#[test]
fn a_copy_this_usta_cannot_read_is_not_its_way_back() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = a_store(&file);
    a_copy(&file, supported_version() + 1, 1);
    let way_back = a_copy(&file, supported_version() - 1, 5);
    store.delete_session(SessionId::new()).unwrap();
    assert_eq!(copies(&file), [way_back]);
}

#[test]
fn a_history_without_a_file_has_no_copies_to_forget() {
    let store = Store::open_in_memory().unwrap();
    store.delete_session(SessionId::new()).unwrap();
    store.forget_old_copies().unwrap();
}
