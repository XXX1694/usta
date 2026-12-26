use std::fs;
use std::path::PathBuf;

use ade_core::{Base, Engine, Lack};
use ade_services::{Bases, Docker, Found, Trouble, Unsure, Work, given_in};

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

const SMALL: u64 = 7 * 1024 * 1024;
const BIG: u64 = 700 * 1024 * 1024;

fn server(shop: &Shop, size: u64, makes: &str) -> Docker {
    let stands = shop.root.join("stands");
    fs::create_dir_all(&stands).unwrap();
    let base = format!("'{}'/\"${{10}}\"", stands.display());
    let does = format!(
        "case \"$8\" in\nlook) if [ -e {base} ]; then echo stands {size}; else echo free {size}; fi ;;\n\
         make) : > {base}; {makes} ;;\ndrop) rm -f {base}; echo gone ;;\nesac"
    );
    at(running(shop).on(&["exec", "db1f", "sh", "-c"], Says::does(&does)))
}

fn working(shop: &Shop) -> Docker {
    server(shop, SMALL, "echo made")
}

fn of(branch: &str) -> Work<'_> {
    Work {
        holder: branch,
        after: None,
        branch: Some(branch),
    }
}

fn verbs(shop: &Shop) -> Vec<String> {
    asked(shop).into_iter().map(|it| it[0].clone()).collect()
}

fn record_of(shop: &Shop, copy: &str) -> String {
    let file = shop.root.join("copies").join(format!("{copy}.base.json"));
    fs::read_to_string(file).unwrap_or_default()
}

fn asked(shop: &Shop) -> Vec<Vec<String>> {
    let calls = shop.pretend.calls().into_iter();
    let execs = calls.filter(|call| call.args[0] == "exec");
    execs.map(|call| call.args[7..].to_vec()).collect()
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
    let bases = Bases::of(&shop.root, Some(working(&shop)), vec![harbor()]);
    let given = bases.gives(&copy, of("task/one"));
    assert_eq!(given.troubles, []);
    assert_eq!(given.names, ["harbor_dev_copy_3"]);
    let own = "postgres://app:s3cret@localhost:5433/harbor_dev_copy_3";
    let expected = ["DATABASE_URL", "DIRECT_URL"].map(|name| (name.to_owned(), own.to_owned()));
    assert_eq!(given.env, expected);
    assert_eq!(bases.known_to(&copy).env, expected, "after a restart too");
    let told = ["make", "harbor_dev", "harbor_dev_copy_3", "app"];
    assert_eq!(asked(&shop)[1..], [told]);

    let switched = Work {
        branch: Some("fix/x"),
        ..of("task/one")
    };
    bases.gives(&copy, switched);
    bases.gives(&copy, of("task/two"));
    assert_eq!(
        verbs(&shop),
        ["look", "make", "look", "look", "make"],
        "the same session keeps its data on any branch, another begins anew"
    );
    let shown = format!("{given:?}");
    assert!(!shown.contains("s3cret"), "{shown}");
    let kept = record_of(&shop, "slot-3");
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
            |shop| {
                let docker = working(shop);
                fs::write(shop.root.join("stands/harbor_dev_copy_1"), "").unwrap();
                Some(docker)
            },
            Trouble::Strange {
                name: "harbor_dev_copy_1".to_owned(),
            },
        ),
    ];
    for (docker, trouble) in ways {
        let docker = docker(&shop);
        let bases = Bases::of(&shop.root, docker, vec![harbor()]);
        let given = bases.gives(&copy, of("task/one"));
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
    let given = bases.gives(&copy, of("task/one"));
    let another = Trouble::IsAnother {
        variable: "DATABASE_URL".to_owned(),
    };
    assert!(given.troubles.contains(&another), "{given:?}");
    assert!(given.env[0].1.ends_with("/ledger_copy_1"));
}

#[test]
fn a_variable_that_cannot_be_read_any_more_leads_nowhere_and_not_to_the_common_base() {
    let shop = Shop::open();
    let one = "DATABASE_URL=postgres://app@localhost:5433/harbor_dev\n";
    let base = Base::Server {
        engine: Engine::Postgres,
        service: "db".to_owned(),
        name: "harbor_dev".to_owned(),
        variables: vec!["DATABASE_URL".to_owned()],
    };
    let copy = copy_of(&shop, "slot-1");
    let ways = [
        (
            "DATABASE_URL=postgres://$WHO@localhost:5433/harbor_dev\n",
            "",
        ),
        (one, "DATABASE_URL=postgres://app@localhost:5433/other\n"),
        ("", ""),
    ];
    for (env, local) in ways {
        fs::write(shop.root.join(".env"), env).unwrap();
        fs::write(shop.root.join(".env.local"), local).unwrap();
        let bases = Bases::of(&shop.root, Some(working(&shop)), vec![base.clone()]);
        for given in [bases.gives(&copy, of("task/one")), bases.known_to(&copy)] {
            let variable = "DATABASE_URL".to_owned();
            assert_eq!(given.troubles, [Trouble::IsUnread { variable }]);
            assert_eq!(given.names, [""; 0]);
            let [(name, address)] = &given.env[..] else {
                panic!("{:?}", given.env);
            };
            assert_eq!(name, "DATABASE_URL");
            assert!(address.contains(".invalid/"), "{address}");
            assert!(!address.contains("localhost"), "{address}");
        }
    }
    assert!(asked(&shop).is_empty(), "nothing is made for nobody");
}

#[test]
fn a_list_that_cannot_be_read_drops_nothing_and_opens_nothing() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV).unwrap();
    let copy = copy_of(&shop, "slot-1");
    let bases = Bases::of(&shop.root, Some(working(&shop)), vec![harbor()]);
    let known = bases.gives(&copy, of("task/one"));
    let lost = Bases::of(&shop.root, Some(working(&shop)), Vec::new());
    let left = lost.leaves_as_it_is(&copy);
    assert_eq!((left.env, left.names), (known.env, known.names));
    assert_eq!(left.troubles, [Trouble::ListIsUnread]);
    assert_eq!(verbs(&shop), ["look", "make"]);
    let new = lost.leaves_as_it_is(&copy_of(&shop, "slot-2"));
    let closed: Vec<&str> = new.env.iter().map(|(name, _)| name.as_str()).collect();
    let here = ["BUILT", "DATABASE_URL", "DIRECT_URL", "LONELY", "TEST_URL"];
    assert_eq!(closed, here, "the far one is nobody's business");
    assert!(new.env.iter().all(|(_, it)| it.contains(".invalid/")));
}

#[test]
fn a_big_base_is_not_copied_and_the_new_work_does_not_see_the_old_data() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV).unwrap();
    let copy = copy_of(&shop, "slot-1");
    let gives =
        |docker, work| Bases::of(&shop.root, Some(docker), vec![harbor()]).gives(&copy, work);
    let too_big = |given: &ade_services::Given| {
        let [Trouble::IsTooBig { name, size, most }] = &given.troubles[..] else {
            panic!("{given:?}");
        };
        assert_eq!((name.as_str(), *size), ("harbor_dev", BIG));
        assert!(most < size);
    };
    let big = |shop| server(shop, BIG, "echo made");
    let given = gives(big(&shop), of("task/one"));
    too_big(&given);
    assert_eq!(
        (given.names.len(), verbs(&shop)),
        (0, vec!["look".to_owned()])
    );

    gives(working(&shop), of("task/one"));
    let kept = gives(big(&shop), of("task/one"));
    assert_eq!((kept.names.len(), kept.troubles.len()), (1, 0), "it stands");
    too_big(&gives(big(&shop), of("task/two")));
    assert_eq!(verbs(&shop).last().unwrap(), "drop");
    assert!(!shop.root.join("stands/harbor_dev_copy_1").exists());
}

#[test]
fn a_base_whose_making_was_not_finished_is_ours_to_make_anew_and_to_drop() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV).unwrap();
    let copy = copy_of(&shop, "slot-1");
    let own = shop.root.join("stands/harbor_dev_copy_1");
    let gives =
        |docker| Bases::of(&shop.root, Some(docker), vec![harbor()]).gives(&copy, of("one"));
    let broken = |shop| server(shop, SMALL, "echo 'it takes too long' >&2; exit 1");
    let given = gives(broken(&shop));
    assert!(
        matches!(&given.troubles[..], [Trouble::Said { .. }]),
        "{given:?}"
    );
    assert_eq!((given.names.len(), own.exists()), (0, true));
    let given = gives(working(&shop));
    assert_eq!((given.names.len(), given.troubles), (1, Vec::new()));
    assert_eq!(
        verbs(&shop),
        ["look", "make", "look", "make"],
        "not half of it"
    );

    gives(broken(&shop));
    let other = copy_of(&shop, "slot-2");
    Bases::of(&shop.root, Some(broken(&shop)), vec![harbor()]).gives(&other, of("two"));
    fs::remove_dir(&other).unwrap();
    let folder = shop.root.join("copies");
    assert_eq!(
        given_in(&shop.root, &folder),
        ["harbor_dev_copy_1", "harbor_dev_copy_2"]
    );
    let bases = Bases::of(&shop.root, Some(working(&shop)), vec![harbor()]);
    bases.takes_back_from_the_gone(&folder);
    assert!(!shop.root.join("stands/harbor_dev_copy_2").exists());
}

#[test]
fn a_base_taken_off_the_list_goes_with_its_copy() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV).unwrap();
    let copy = copy_of(&shop, "slot-1");
    let gives = |list| Bases::of(&shop.root, Some(working(&shop)), list).gives(&copy, of("one"));
    gives(vec![harbor()]);
    let file = vec![Base::File {
        path: "dev.sqlite3".to_owned(),
    }];
    let given = gives(file.clone());
    assert_eq!(given.names, [""; 0]);
    assert_eq!(
        given_in(&shop.root, &shop.root.join("copies")),
        ["harbor_dev_copy_1"]
    );
    fs::remove_dir(&copy).unwrap();
    let bases = Bases::of(&shop.root, Some(working(&shop)), file);
    bases.takes_back_from_the_gone(&shop.root.join("copies"));
    assert_eq!(verbs(&shop).last().unwrap(), "drop");
    assert_eq!(record_of(&shop, "slot-1"), "");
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
    let given = bases.gives(&copy, of("task/one"));
    assert_eq!((given.files, given.troubles), (vec![path], Vec::new()));
    let own = format!("sqlite:///{}", copy.join("dev.sqlite3").display());
    assert_eq!(given.env, [("DATABASE_URL".to_owned(), own)]);
    puts("Ishim");
    bases.gives(&copy, of("task/one"));
    assert_eq!(ships(), 1, "the same work keeps its data");
    bases.gives(&copy, of("task/two"));
    assert_eq!(ships(), 2, "another begins with the common one");
}

#[test]
fn the_base_of_a_copy_that_is_gone_is_dropped_and_only_that() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV).unwrap();
    let (gone, stays) = (copy_of(&shop, "slot-1"), copy_of(&shop, "slot-2"));
    let bases = Bases::of(&shop.root, Some(working(&shop)), vec![harbor()]);
    for copy in [&gone, &stays] {
        assert_eq!(bases.gives(copy, of("one")).names.len(), 1);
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
    let off = |docker| Bases::of(&shop.root, docker, Vec::new()).gives(&stays, of("one"));
    assert_eq!(off(None).env, []);
    let env = ade_services::env_of_a_copy(&stays).unwrap();
    assert!(env.is_empty(), "its checks go where its agent goes");
    assert!(folder.join("slot-2.base.json").exists(), "Docker is silent");
    off(Some(working(&shop)));
    assert!(!folder.join("slot-2.base.json").exists(), "turned off");
}
