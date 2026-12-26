use std::os::unix::fs::symlink;
use std::path::Path;

use ade_services::{Given, env_of_a_copy};
use rusqlite::Connection;
use sha2::{Digest as _, Sha256};

use super::*;

const FILE: &str = "dev.sqlite3";

fn puts(file: &Path, name: &str) {
    let base = Connection::open(file).unwrap();
    base.execute_batch("CREATE TABLE IF NOT EXISTS ships (name TEXT);")
        .unwrap();
    base.execute("INSERT INTO ships VALUES (?1)", [name])
        .unwrap();
}

fn ships(file: &Path) -> Vec<String> {
    let base = Connection::open(file).unwrap();
    let mut all = base.prepare("SELECT name FROM ships").unwrap();
    let all = all.query_map([], |row| row.get(0)).unwrap();
    all.map(Result::unwrap).collect()
}

struct Harbor {
    shop: Shop,
    copy: PathBuf,
}

impl Harbor {
    fn with_a_common_base() -> Self {
        let shop = Shop::open();
        let common = shop.root.join(FILE);
        puts(&common, "Aral");
        let env = format!("DATABASE_URL=sqlite:///{}\n", common.display());
        fs::write(shop.root.join(".env"), env).unwrap();
        let copy = copy_of(&shop, "slot-1");
        Self { shop, copy }
    }

    fn own(&self) -> PathBuf {
        self.copy.join(FILE)
    }

    fn gives(&self, is_on: bool, work: &str) -> Given {
        let file = Base::File {
            path: FILE.to_owned(),
        };
        let approved = is_on.then_some(file).into_iter().collect();
        Bases::of(&self.shop.root, None, approved).gives(&self.copy, of(work))
    }

    fn came_with(&self, record: &str) {
        fs::write(self.copy.with_extension("brought.json"), record).unwrap();
    }

    fn came_as_it_is(&self) {
        let print = Sha256::digest(fs::read(self.own()).unwrap());
        let print: String = print.iter().map(|byte| format!("{byte:02x}")).collect();
        let file = format!(r#""{FILE}":{{"sha256":"{print}","is_link":false}}"#);
        self.came_with(&format!(r#"{{"files":{{{file}}}}}"#));
    }
}

fn was_there() -> Trouble {
    Trouble::WasThere {
        path: FILE.to_owned(),
    }
}

#[test]
fn a_file_that_stood_in_the_copy_before_is_not_written_over() {
    let harbor = Harbor::with_a_common_base();
    puts(&harbor.own(), "Tengiz");
    assert_eq!(harbor.gives(false, "one"), Given::default());
    for work in ["one", "one", "two"] {
        let given = harbor.gives(true, work);
        assert_eq!(ships(&harbor.own()), ["Tengiz"], "{work}");
        assert_eq!(given.troubles, [was_there()]);
        assert_eq!(given.files, [""; 0], "it is not said to be ours");
        assert!(!given.lacks_a_base(), "the copy has one");
        let own = format!("sqlite:///{}", harbor.own().display());
        assert_eq!(given.env, [("DATABASE_URL".to_owned(), own)]);
    }
    assert_eq!(ships(&harbor.shop.root.join(FILE)), ["Aral"]);
}

#[test]
fn rows_that_are_still_beside_the_file_are_not_thrown_away() {
    let harbor = Harbor::with_a_common_base();
    let open = Connection::open(harbor.own()).unwrap();
    open.pragma_update(None, "journal_mode", "WAL").unwrap();
    open.execute_batch("CREATE TABLE ships (name TEXT);")
        .unwrap();
    harbor.came_as_it_is();
    open.execute("INSERT INTO ships VALUES ('Tengiz')", [])
        .unwrap();
    assert_eq!(harbor.gives(true, "one").troubles, [was_there()]);
    assert_eq!(ships(&harbor.own()), ["Tengiz"]);
    drop(open);
}

#[test]
fn a_base_we_gave_outlives_being_turned_off_and_on() {
    let harbor = Harbor::with_a_common_base();
    assert_eq!(harbor.gives(true, "one").files, [FILE]);
    puts(&harbor.own(), "Tengiz");
    let off = harbor.gives(false, "one");
    assert_eq!(off, Given::default(), "it uses the common one again");
    assert!(env_of_a_copy(&harbor.copy).unwrap().is_empty());
    let on = harbor.gives(true, "one");
    assert_eq!(ships(&harbor.own()), ["Aral", "Tengiz"]);
    assert_eq!((on.files.len(), on.troubles), (1, Vec::new()));

    harbor.gives(false, "two");
    let on = harbor.gives(true, "three");
    assert_eq!(on.troubles, [was_there()], "whose it is now nobody knows");
    assert_eq!(ships(&harbor.own()), ["Aral", "Tengiz"]);

    fs::remove_dir_all(&harbor.copy).unwrap();
    harbor.gives(true, "three");
    let bases = Bases::of(&harbor.shop.root, None, Vec::new());
    fs::remove_dir_all(&harbor.copy).unwrap();
    bases.takes_back_from_the_gone(&harbor.shop.root.join("copies"));
    assert_eq!(record_of(&harbor.shop, "slot-1"), "", "it goes with it");
}

#[test]
fn a_file_that_came_along_with_the_copy_gives_way_until_somebody_changed_it() {
    for is_changed in [false, true] {
        let harbor = Harbor::with_a_common_base();
        puts(&harbor.own(), "Balkhash");
        harbor.came_as_it_is();
        if is_changed {
            puts(&harbor.own(), "Tengiz");
        }
        let given = harbor.gives(true, "one");
        let (names, troubles) = match is_changed {
            true => (vec!["Balkhash", "Tengiz"], vec![was_there()]),
            false => (vec!["Aral"], Vec::new()),
        };
        assert_eq!(ships(&harbor.own()), names);
        assert_eq!(given.troubles, troubles);
    }
}

#[test]
fn a_file_of_a_folder_that_came_along_gives_way_until_somebody_touched_it() {
    use std::os::unix::fs::MetadataExt as _;
    for later in [0, -1] {
        let harbor = Harbor::with_a_common_base();
        puts(&harbor.own(), "Balkhash");
        let meta = fs::metadata(harbor.own()).unwrap();
        let until = meta.ctime() + later;
        harbor.came_with(&format!(
            r#"{{"folders":[{{"path":"{FILE}","from":{{"seconds":0,"nanos":0}},
            "until":{{"seconds":{until},"nanos":{}}}}}]}}"#,
            meta.ctime_nsec()
        ));
        let given = harbor.gives(true, "one");
        assert_eq!(given.troubles.is_empty(), later == 0, "{given:?}");
        let names = if later == 0 { ["Aral"] } else { ["Balkhash"] };
        assert_eq!(ships(&harbor.own()), names);
    }
}

#[test]
fn a_link_is_no_data_and_never_leads_to_the_common_base() {
    let harbor = Harbor::with_a_common_base();
    let common = harbor.shop.root.join(FILE);
    let is_a_link = || fs::symlink_metadata(harbor.own()).unwrap().is_symlink();
    for work in ["one", "one", "two"] {
        if harbor.own().exists() {
            fs::remove_file(harbor.own()).unwrap();
        }
        symlink(&common, harbor.own()).unwrap();
        let given = harbor.gives(true, work);
        assert_eq!((given.files.len(), given.troubles), (1, Vec::new()));
        assert!(!is_a_link(), "{work}");
        puts(&harbor.own(), "Tengiz");
        assert_eq!(ships(&harbor.own()), ["Aral", "Tengiz"]);
        assert_eq!(ships(&common), ["Aral"], "the agent writes to its own");
    }
}

#[test]
fn an_empty_file_is_nobodys_data() {
    let harbor = Harbor::with_a_common_base();
    fs::write(harbor.own(), "").unwrap();
    assert_eq!(harbor.gives(true, "one").troubles, []);
    assert_eq!(ships(&harbor.own()), ["Aral"]);
}

#[test]
fn what_could_not_be_written_down_is_told() {
    let harbor = Harbor::with_a_common_base();
    fs::create_dir(harbor.shop.root.join("copies/slot-1.base.json")).unwrap();
    let given = harbor.gives(true, "one");
    assert!(given.not_written().is_some(), "{given:?}");
    assert!(given.lacks_a_base());
}

#[test]
fn a_record_that_cannot_be_read_closes_the_common_base() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV).unwrap();
    let copy = copy_of(&shop, "slot-1");
    let bases = Bases::of(&shop.root, Some(working(&shop)), vec![harbor()]);
    bases.gives(&copy, of("one"));
    fs::write(shop.root.join("copies/slot-1.base.json"), "{ half").unwrap();
    let known = bases.known_to(&copy);
    assert_eq!(known.troubles, [Trouble::ListIsUnread]);
    let own = |(name, _): &&(String, String)| name == "DATABASE_URL";
    let (_, address) = known.env.iter().find(own).unwrap();
    assert!(address.contains(".invalid/"), "{address}");
    assert!(known.env.iter().all(|(_, it)| !it.contains("localhost")));

    let given = bases.gives(&copy, of("one"));
    let name = "harbor_dev_copy_1".to_owned();
    assert_eq!(given.troubles, [Trouble::Strange { name }]);
    assert!(given.env[0].1.ends_with("/harbor_dev_copy_1"), "{given:?}");
}
