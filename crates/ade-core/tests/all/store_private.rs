use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use ade_core::{
    BusEvent, Project, Stage, Store, TaskSession, TraceEvent, TraceKind, TracePayload, disk, renew,
    time,
};

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn all_in(folder: &Path) -> Vec<(String, u32)> {
    let entries = fs::read_dir(folder).unwrap().map(Result::unwrap);
    let named = |entry: fs::DirEntry| entry.file_name().to_string_lossy().into_owned();
    let mut found: Vec<_> = entries
        .map(|entry| (mode(&entry.path()), named(entry)))
        .map(|(mode, name)| (name, mode))
        .collect();
    found.sort();
    found
}

#[test]
fn nobody_else_reads_the_store() {
    let folder = tempfile::tempdir().unwrap();
    let own = folder.path().join("deep/Usta");
    disk::create_own_folder(&own).unwrap();
    assert_eq!(mode(&own), 0o700);
    assert_eq!(mode(own.parent().unwrap()), 0o700);
    let file = own.join("usta.db");
    let shop = Project::new("shop", "/work/shop");

    let store = Store::open(&file).unwrap();
    store.upsert_project(&shop).unwrap();

    let closed = |names: &[&str]| -> Vec<(String, u32)> {
        let names = names.iter().map(|name| ((*name).to_owned(), 0o600));
        names.collect()
    };
    let whole = closed(&["usta.db", "usta.db-shm", "usta.db-wal"]);
    assert_eq!(all_in(&own), whole);

    for (name, _) in &whole {
        fs::set_permissions(own.join(name), Permissions::from_mode(0o644)).unwrap();
    }
    let again = Store::open(&file).unwrap();
    assert_eq!(
        all_in(&own),
        whole,
        "what an earlier Usta left open is closed"
    );
    drop((store, again));

    let kept = renew(&file, time::now()).unwrap();
    assert_eq!((mode(&kept), mode(&file)), (0o600, 0o600));
}

#[test]
fn only_a_folder_that_is_named_is_closed() {
    let folder = tempfile::tempdir().unwrap();
    let shared = folder.path().join("shared");
    fs::create_dir(&shared).unwrap();
    fs::set_permissions(&shared, Permissions::from_mode(0o755)).unwrap();
    disk::create_own_folder(&shared).unwrap();
    Store::open(&shared.join("usta.db")).unwrap();
    assert_eq!(mode(&shared), 0o755, "it may be a folder of others");
    disk::close_folder(&shared).unwrap();
    assert_eq!(mode(&shared), 0o700);
    disk::close_file(&shared).unwrap();
    assert_eq!(mode(&shared), 0o700, "a folder is not a file");
}

fn talk(store: &Store, word: &str) -> TaskSession {
    let session = TaskSession::new(format!("A boat to {word}"), word, "/work/harbor_app");
    store
        .record(&[BusEvent::Session(session.clone().into())])
        .unwrap();
    for times in [1, 40, 9_000] {
        let text = format!("to {word} and back, ").repeat(times);
        let event = TraceEvent::new(session.id, Stage::Direct, "claude", TraceKind::Prompt, word);
        let event = event.with_payload(TracePayload::Text { text });
        store.record(&[BusEvent::Trace(event.into())]).unwrap();
    }
    session
}

fn files_with(folder: &Path, word: &str) -> Vec<String> {
    let has = |name: &String| {
        let bytes = fs::read(folder.join(name)).unwrap();
        bytes
            .windows(word.len())
            .any(|part| part == word.as_bytes())
    };
    let names = all_in(folder).into_iter().map(|(name, _)| name);
    names.filter(has).collect()
}

#[test]
fn the_words_of_a_deleted_talk_are_in_no_byte_of_the_closed_file() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = Store::open(&file).unwrap();
    let (gone, stays) = (talk(&store, "zanzibar"), talk(&store, "harbour"));
    drop(store);
    assert_eq!(files_with(folder.path(), "zanzibar"), ["usta.db"]);

    let store = Store::open(&file).unwrap();
    store.delete_session(gone.id).unwrap();
    while store.forget_the_deleted(64).unwrap() {}
    drop(store);
    assert!(files_with(folder.path(), "zanzibar").is_empty());
    assert_eq!(files_with(folder.path(), "harbour"), ["usta.db"]);
    let store = Store::open(&file).unwrap();
    let found = store.find_spoken("harbour", 5).unwrap();
    assert_eq!(found[0].session, stays.id);
}
