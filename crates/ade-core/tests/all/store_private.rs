use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use ade_core::{Project, Store, disk, renew, time};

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
