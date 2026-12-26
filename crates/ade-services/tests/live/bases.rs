use std::fs;
use std::path::PathBuf;
use std::process::Command;

use ade_core::{Base, Engine};
use ade_services::{Bases, Docker, Found, Trouble, Work};
use tempfile::TempDir;

use crate::{asks, until};

const PROJECT: &str = "usta-test-bases";
const COMPOSE: &str = include_str!("bases/compose.yaml");
const ENV: &str = "DATABASE_URL=postgres://app:usta-test@localhost:48020/harbor_dev\n\
MYSQL_URL=mysql://app:usta-test@127.0.0.1:48021/harbor_dev\n\
MARIA_URL=mariadb://app:usta-test@127.0.0.1:48022/harbor_dev\n";
const MAKES: &str = "CREATE TABLE ships (name TEXT); INSERT INTO ships VALUES ('Aral');";

fn of(branch: &str) -> Work<'_> {
    Work {
        holder: branch,
        after: None,
        branch: Some(branch),
    }
}

struct Yard {
    root: PathBuf,
    docker: Docker,
    _room: TempDir,
}

impl Yard {
    fn stands() -> Self {
        let room = TempDir::new().unwrap();
        let root = room.path().join("harbor");
        fs::create_dir_all(root.join("copies")).unwrap();
        fs::write(root.join("compose.yaml"), COMPOSE).unwrap();
        fs::write(root.join(".env"), ENV).unwrap();
        let root = root.canonicalize().unwrap();
        let up = ["compose", "up", "-d", "--wait"];
        let up = Command::new("docker").args(up).current_dir(&root).status();
        assert!(up.unwrap().success());
        Self {
            root,
            docker: Docker::locate().unwrap(),
            _room: room,
        }
    }

    fn says(&self, service: &str, base: &str, line: &str) -> Option<String> {
        let own = format!("{PROJECT}-{service}-1");
        let mut words = vec!["exec", &own];
        match service {
            "db" => words.extend(["psql", "-U", "app", "-X", "-A", "-t", "-d", base, "-c"]),
            "mysql" => words.extend(["mysql", "-uapp", "-pusta-test", "-N", "-B", base, "-e"]),
            _ => words.extend(["mariadb", "-uapp", "-pusta-test", "-N", "-B", base, "-e"]),
        }
        words.push(line);
        let told = Command::new("docker").args(&words).output().unwrap();
        let answer = String::from_utf8_lossy(&told.stdout).trim().to_owned();
        told.status.success().then_some(answer)
    }

    fn ships(&self, service: &str, base: &str) -> Option<String> {
        self.says(service, base, "SELECT count(*) FROM ships")
    }

    fn copy(&self, name: &str) -> PathBuf {
        let copy = self.root.join("copies").join(name);
        fs::create_dir_all(&copy).unwrap();
        copy
    }
}

impl Drop for Yard {
    fn drop(&mut self) {
        let down = ["compose", "-p", PROJECT, "down", "-v"];
        let _ = Command::new("docker")
            .args(down)
            .current_dir(&self.root)
            .status();
    }
}

#[test]
#[ignore = "it needs a Docker of its own: push a branch live/<name>"]
fn every_copy_has_a_base_of_its_own_in_a_real_postgres_mysql_and_mariadb() {
    let yard = Yard::stands();
    let services = ["db", "mysql", "maria"];
    for service in services {
        until(service, || {
            yard.says(service, "harbor_dev", "SELECT 1").is_some()
        });
        assert!(yard.says(service, "harbor_dev", MAKES).is_some());
    }
    let found = Found::in_the_project(&yard.root, Some(&yard.docker), <[String]>::to_vec);
    println!("{found:?}");
    let known: Vec<(Engine, &str)> = found
        .bases
        .iter()
        .map(|base| match base {
            Base::Server {
                engine, service, ..
            } => (*engine, service.as_str()),
            Base::File { path } => panic!("{path}"),
        })
        .collect();
    assert_eq!(
        known,
        [
            (Engine::Postgres, "db"),
            (Engine::Mysql, "maria"),
            (Engine::Mysql, "mysql"),
        ]
    );
    assert!(found.unsure.is_empty());

    let bases = Bases::of(&yard.root, Some(yard.docker.clone()), found.bases);
    let (one, two) = (yard.copy("slot-1"), yard.copy("slot-2"));
    let one_is = one.to_string_lossy().into_owned();
    for copy in [&one, &two] {
        let given = bases.gives(copy, of(&copy.to_string_lossy()));
        println!("{given:?}");
        assert_eq!(given.troubles, []);
        assert_eq!(given.names.len(), 3);
    }
    for service in services {
        let more = "INSERT INTO ships VALUES ('Ishim')";
        assert!(yard.says(service, "harbor_dev_copy_1", more).is_some());
        let ships = |base: &str| yard.ships(service, base).unwrap();
        assert_eq!(
            ships("harbor_dev"),
            "1",
            "{service}: the common one is whole"
        );
        assert_eq!(ships("harbor_dev_copy_1"), "2", "{service}");
        assert_eq!(ships("harbor_dev_copy_2"), "1", "{service}");
    }
    let switched = Work {
        branch: Some("fix/x"),
        ..of(&one_is)
    };
    assert_eq!(bases.gives(&one, switched).troubles, []);
    bases.gives(&two, of("task/two"));
    for service in services {
        let ships = |base: &str| yard.ships(service, base).unwrap();
        assert_eq!(ships("harbor_dev_copy_1"), "2", "{service}: kept");
        assert_eq!(ships("harbor_dev_copy_2"), "1", "{service}: anew");
    }

    let strange = yard.copy("slot-7");
    let makes = "CREATE DATABASE harbor_dev_copy_7";
    assert!(yard.says("db", "harbor_dev", makes).is_some());
    let told = bases.gives(&strange, of("strange")).troubles;
    let name = "harbor_dev_copy_7".to_owned();
    assert_eq!(told, [Trouble::Strange { name }], "it is not ours");

    let grows = "INSERT INTO ships SELECT repeat(md5(i::text), 40000) \
        FROM generate_series(1, 480) AS i";
    let stays = "ALTER TABLE ships ALTER COLUMN name SET STORAGE EXTERNAL";
    for line in [stays, grows] {
        assert!(yard.says("db", "harbor_dev", line).is_some());
    }
    let given = bases.gives(&yard.copy("slot-5"), of("five"));
    println!("{given:?}");
    assert!(matches!(&given.troubles[..], [Trouble::IsTooBig { .. }]));
    assert_eq!(yard.ships("db", "harbor_dev_copy_5"), None);
    assert!(yard.ships("mysql", "harbor_dev_copy_5").is_some());

    fs::remove_dir(&one).unwrap();
    bases.takes_back_from_the_gone(&yard.root.join("copies"));
    for service in services {
        assert_eq!(yard.ships(service, "harbor_dev_copy_1"), None, "{service}");
        assert!(yard.ships(service, "harbor_dev_copy_2").is_some());
        assert!(yard.ships(service, "harbor_dev").is_some());
    }
    let stop = ["stop", &format!("{PROJECT}-db-1")];
    asks("docker", &stop);
    let sleeps = Trouble::ServiceSleeps {
        service: "db".to_owned(),
    };
    let given = bases.gives(&yard.copy("slot-4"), of("four"));
    assert_eq!(given.troubles, [sleeps]);
}
