use std::fs;
use std::path::PathBuf;

use ade_core::{Base, Engine, Lack};
use ade_services::{Bases, Docker, Found, Trouble, Unsure};

use crate::pretend::{Says, Tool};
use crate::support::{Shop, at};

const ENV: &str = "DATABASE_URL=postgres://app:s3cret@localhost:5433/harbor_dev\n\
DIRECT_URL=postgres://app:s3cret@localhost:5433/harbor_dev\n\
TEST_URL=postgres://app:s3cret@localhost:5433/harbor_test\n\
FAR_URL=postgres://app@db.example.com/harbor\n\
LONELY=mysql://app@127.0.0.1:3399/harbor\n\
BUILT=postgres://$WHO@localhost/harbor\n";
const CONFIG: &str = r#"{"name":"harbor","services":{"db":{"ports":[
{"target":5432,"published":"5433","host_ip":"127.0.0.1"}]},"web":{}}}"#;

fn every(paths: &[String]) -> Vec<String> {
    paths.to_vec()
}

fn harbor() -> Base {
    Base::Server {
        engine: Engine::Postgres,
        service: "db".to_owned(),
        name: "harbor_dev".to_owned(),
        variables: vec!["DATABASE_URL".to_owned(), "DIRECT_URL".to_owned()],
    }
}

fn copy_of(shop: &Shop, name: &str) -> PathBuf {
    let copy = shop.root.join("copies").join(name);
    fs::create_dir_all(&copy).unwrap();
    copy
}

fn running(shop: &Shop) -> Tool {
    let kept = shop.keeps("db", "running", "Up 2 days (healthy)").line();
    shop.docker().on(&["ps", "-a"], Says::printed(&kept))
}

fn answering(shop: &Shop, says: &str) -> Docker {
    let says = Says::printed(&format!("{says}\n"));
    at(running(shop).on(&["exec", "db1f", "sh", "-c"], says))
}

fn asked(shop: &Shop) -> Vec<Vec<String>> {
    let calls = shop.pretend.calls().into_iter();
    let execs = calls.filter(|call| call.args[0] == "exec");
    execs.map(|call| call.args[6..].to_vec()).collect()
}

#[test]
fn the_bases_of_a_project_are_found_and_what_is_not_known_is_named() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV).unwrap();
    let tool = shop
        .docker()
        .on(
            &["compose", "--profile", "*", "config", "--format", "json"],
            Says::printed(CONFIG),
        )
        .on(
            &["compose", "--profile", "*", "config", "--hash", "*"],
            Says::printed("db 8965\nweb 11\n"),
        );
    let found = Found::in_the_project(&shop.root, Some(&at(tool)), every);
    let test = Base::Server {
        engine: Engine::Postgres,
        service: "db".to_owned(),
        name: "harbor_test".to_owned(),
        variables: vec!["TEST_URL".to_owned()],
    };
    assert_eq!(found.bases, [harbor(), test]);
    let named = |name: &str| name.to_owned();
    assert_eq!(
        found.unsure,
        [
            Unsure::IsBuilt {
                variable: named("BUILT")
            },
            Unsure::IsElsewhere {
                variable: named("FAR_URL")
            },
            Unsure::IsNobodys {
                variable: named("LONELY"),
                port: 3399
            },
        ]
    );
    let alone = Found::in_the_project(&shop.root, None, every);
    assert!(alone.bases.is_empty(), "without Docker nothing is claimed");
}

#[test]
fn a_new_copy_gets_its_own_base_under_the_names_the_project_reads() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV).unwrap();
    let copy = copy_of(&shop, "slot-3");
    let docker = answering(&shop, "made");
    let bases = Bases::of(&shop.root, Some(docker), vec![harbor()]);
    let given = bases.gives(&copy, Some("task/one"));
    assert_eq!(given.troubles, []);
    assert_eq!(given.names, ["harbor_dev_copy_3"]);
    let own = "postgres://app:s3cret@localhost:5433/harbor_dev_copy_3";
    let expected = ["DATABASE_URL", "DIRECT_URL"].map(|name| (name.to_owned(), own.to_owned()));
    assert_eq!(given.env, expected);
    assert_eq!(bases.known_to(&copy).env, expected, "after a restart too");
    let told = ["make", "harbor_dev", "harbor_dev_copy_3", "app", ""];
    assert_eq!(asked(&shop), [told]);

    bases.gives(&copy, Some("task/one"));
    bases.gives(&copy, Some("task/two"));
    let verbs: Vec<(String, String)> = asked(&shop)
        .into_iter()
        .map(|words| (words[0].clone(), words[4].clone()))
        .collect();
    let of = |verb: &str, ours: &str| (verb.to_owned(), ours.to_owned());
    assert_eq!(
        verbs,
        [of("make", ""), of("keep", "ours"), of("make", "ours")],
        "the same work keeps its data, another begins anew"
    );
    let shown = format!("{given:?}");
    assert!(!shown.contains("s3cret"), "{shown}");
    let kept = fs::read_to_string(shop.root.join("copies/slot-3.base.json")).unwrap();
    assert!(!kept.contains("s3cret"), "{kept}");
}

#[test]
fn a_copy_never_falls_back_to_the_common_base() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV).unwrap();
    let copy = copy_of(&shop, "slot-1");
    let own = "postgres://app:s3cret@localhost:5433/harbor_dev_copy_1";
    type Stands = fn(&Shop) -> Option<Docker>;
    let ways: [(Stands, Trouble); 3] = [
        (|_| None, Trouble::Docker(Lack::NoProgram)),
        (
            |shop| Some(at(shop.docker().on(&["ps", "-a"], Says::silent()))),
            Trouble::ServiceSleeps {
                service: "db".to_owned(),
            },
        ),
        (
            |shop| Some(answering(shop, "strange")),
            Trouble::Strange {
                name: "harbor_dev_copy_1".to_owned(),
            },
        ),
    ];
    for (docker, trouble) in ways {
        let docker = docker(&shop);
        let bases = Bases::of(&shop.root, docker, vec![harbor()]);
        let given = bases.gives(&copy, Some("task/one"));
        assert_eq!(given.troubles, [trouble]);
        assert_eq!(given.names, [""; 0], "it has none and does not claim one");
        assert_eq!(given.env[0].1, own);
    }
}

#[test]
fn an_address_that_changed_after_the_answer_is_told_and_not_followed() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV.replace("harbor_dev", "ledger")).unwrap();
    let copy = copy_of(&shop, "slot-1");
    let bases = Bases::of(&shop.root, None, vec![harbor()]);
    let given = bases.gives(&copy, None);
    let another = Trouble::IsAnother {
        variable: "DATABASE_URL".to_owned(),
    };
    assert!(given.troubles.contains(&another), "{given:?}");
    assert!(given.env[0].1.ends_with("/ledger_copy_1"));
}

#[test]
fn a_file_is_copied_once_for_a_piece_of_work_and_goes_with_its_copy() {
    let shop = Shop::open();
    let file = shop.root.join("dev.sqlite3");
    let puts = |name: &str| {
        let base = rusqlite::Connection::open(&file).unwrap();
        base.execute_batch("CREATE TABLE IF NOT EXISTS ships (name TEXT);")
            .unwrap();
        base.execute("INSERT INTO ships VALUES (?1)", [name])
            .unwrap();
    };
    puts("Aral");
    let whole = file.to_string_lossy();
    let env = format!("DATABASE_URL=sqlite:///{whole}\nOTHER=1\n");
    fs::write(shop.root.join(".env"), env).unwrap();
    let copy = copy_of(&shop, "slot-2");
    let found = Found::in_the_project(&shop.root, None, every);
    let path = "dev.sqlite3".to_owned();
    assert_eq!(found.bases, [Base::File { path: path.clone() }]);
    let bases = Bases::of(&shop.root, None, found.bases);
    let ships = || -> i64 {
        let base = rusqlite::Connection::open(copy.join("dev.sqlite3")).unwrap();
        base.query_row("SELECT count(*) FROM ships", [], |row| row.get(0))
            .unwrap()
    };
    let given = bases.gives(&copy, Some("task/one"));
    assert_eq!((given.files, given.troubles), (vec![path], Vec::new()));
    let own = format!("sqlite:///{}", copy.join("dev.sqlite3").display());
    assert_eq!(given.env, [("DATABASE_URL".to_owned(), own)]);
    puts("Ishim");
    bases.gives(&copy, Some("task/one"));
    assert_eq!(ships(), 1, "the same work keeps its data");
    bases.gives(&copy, Some("task/two"));
    assert_eq!(ships(), 2, "another begins with the common one");
}

#[test]
fn the_base_of_a_copy_that_is_gone_is_dropped_and_only_that() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV).unwrap();
    let (gone, stays) = (copy_of(&shop, "slot-1"), copy_of(&shop, "slot-2"));
    let bases = Bases::of(&shop.root, Some(answering(&shop, "made")), vec![harbor()]);
    for copy in [&gone, &stays] {
        bases.gives(copy, None);
    }
    fs::remove_dir(&gone).unwrap();
    let folder = shop.root.join("copies");
    let sleeping = Bases::of(&shop.root, None, vec![harbor()]);
    sleeping.takes_back_from_the_gone(&folder);
    assert!(
        folder.join("slot-1.base.json").exists(),
        "without Docker it waits"
    );
    bases.takes_back_from_the_gone(&folder);
    let dropped = asked(&shop).pop().unwrap();
    assert_eq!(dropped[..3], ["drop", "harbor_dev", "harbor_dev_copy_1"]);
    assert!(!folder.join("slot-1.base.json").exists());
    assert!(folder.join("slot-2.base.json").exists());
    let off = Bases::of(&shop.root, Some(answering(&shop, "gone")), Vec::new());
    assert_eq!(off.gives(&stays, None).env, []);
    assert!(!folder.join("slot-2.base.json").exists(), "turned off");
}
