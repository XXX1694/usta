use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use ade_core::given;
use ade_core::veil::Values;
use ade_services::{
    Act, Blueprint, Condition, Docker, Holder, Log, Lsof, Order, Place, Ready, Service, Taken,
};
use tempfile::TempDir;

use crate::{asks, runs, until};

const PROJECT: &str = "usta-test-shop";
const SOMEBODY: &str = "somebody-elses";
const COMPOSE: &str = include_str!("shop/compose.yaml");
const BEAT: Duration = Duration::from_millis(100);
const MOST_LINES: usize = 5_000;

struct Net {
    docker: Docker,
    place: Place,
    root: PathBuf,
    _room: TempDir,
}

impl Net {
    fn laid() -> Self {
        let room = TempDir::new().unwrap();
        let root = room.path().join("shop, the test");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("compose.yaml"), COMPOSE).unwrap();
        let root = root.canonicalize().unwrap();
        let image = "postgres:16-alpine";
        asks(
            "docker",
            &["run", "-d", "--name", SOMEBODY, image, "sleep", "3600"],
        );
        Self {
            docker: Docker::locate().unwrap(),
            place: Place::new(&root, []),
            root,
            _room: room,
        }
    }

    fn service(&self, name: &str) -> Service {
        let seen = self.docker.look(&self.place).unwrap();
        let mut all = seen.services.into_iter();
        all.find(|service| service.name == name).unwrap()
    }

    fn is(&self, name: &str, condition: Condition) {
        until(name, || self.service(name).condition == condition);
    }

    fn ready(&self, act: &Act, allowed: Option<&Blueprint>) -> Ready {
        let is_allowed = |file: &Blueprint| allowed.is_some_and(|it| it.print == file.print);
        let lsof = Lsof::locate();
        let ready = self
            .docker
            .prepare(act, &self.place, is_allowed, lsof.as_ref());
        ready.unwrap()
    }

    fn does(&self, act: &Act, allowed: Option<&Blueprint>) {
        let Ready::Goes(Order { line, folder, .. }) = self.ready(act, allowed) else {
            panic!("{act:?} does not go");
        };
        println!("{line}");
        assert!(runs(&line, &folder), "{line}");
    }

    fn others() -> String {
        asks(
            "docker",
            &["ps", "-aq", "--filter", &format!("name={SOMEBODY}")],
        )
    }
}

impl Drop for Net {
    fn drop(&mut self) {
        let down = [
            "compose",
            "-p",
            PROJECT,
            "--profile",
            "busy",
            "--profile",
            "loud",
            "down",
            "-v",
        ];
        let _ = Command::new("docker")
            .args(down)
            .current_dir(&self.root)
            .status();
        let _ = Command::new("docker").args(["rm", "-f", SOMEBODY]).status();
    }
}

#[test]
#[ignore = "it needs a Docker of its own: push a branch live/<name>"]
fn the_services_of_a_real_docker_are_seen_started_and_stopped() {
    let net = Net::laid();
    let others = Net::others();
    let seen = net.docker.look(&net.place).unwrap();
    let names: Vec<&str> = seen.services.iter().map(|it| it.name.as_str()).collect();
    println!("{names:?}");
    assert!(names.contains(&"db") && names.contains(&"busy"));
    assert!(seen.services.iter().all(|service| !service.is_made));
    assert!(seen.others.iter().any(|other| other.name == SOMEBODY));

    let Ready::Differs(file) = net.ready(&Act::StartAll, None) else {
        panic!("the first start asks");
    };
    net.does(&Act::StartAll, Some(&file));
    net.is("db", Condition::Healthy);
    net.is("web", Condition::Running);
    net.is("crash", Condition::Failed(3));
    net.is("sick", Condition::Unhealthy);
    net.is("sleeper", Condition::Running);
    let db = net.service("db");
    assert_eq!(db.ports[0].published, 48_010);
    assert!(!db.ports[0].is_open_to_the_network);

    let log = Log::of_a_service(&net.docker, PROJECT, "crash", BEAT, || {}).unwrap();
    until("the log of crash", || !log.page().lines.is_empty());
    let page = log.page();
    assert_eq!(page.faults(), 1);
    let lines: Vec<&str> = page.lines.iter().map(|line| &*line.text).collect();
    let given = given::log(&lines.join("\n"), &Values::default());
    println!("{}", given.text);
    assert!(given.text.contains("ERROR cannot read config"));
    assert!(!given.text.contains("USTALEAK"));

    let busy = net.ready(&Act::Start("busy".to_owned()), Some(&file));
    let Ready::PortIsTaken { port, taken, .. } = busy else {
        panic!("the port is taken: {busy:?}");
    };
    let holder = Holder::Service {
        name: "db".to_owned(),
        project: Some(PROJECT.to_owned()),
    };
    println!("{taken:?}");
    assert_eq!((port, taken), (48_010, Taken::By(holder)));

    let sleeper = Log::of_a_service(&net.docker, PROJECT, "sleeper", BEAT, || {}).unwrap();
    until("the sleeper to speak", || sleeper.page().lines.len() == 1);
    net.does(&Act::Stop(net.service("sleeper")), None);
    net.is("sleeper", Condition::Stopped);
    println!("a stopped service ends its log: {}", sleeper.page().is_over);
    net.does(&Act::Start("sleeper".to_owned()), Some(&file));
    net.is("sleeper", Condition::Running);
    until("the log to go on or to end", || {
        let page = sleeper.page();
        page.lines.len() == 2 || page.is_over
    });
    println!("lines after a new start: {}", sleeper.page().lines.len());
    net.does(&Act::StopAll, None);
    net.is("db", Condition::Stopped);
    assert_eq!(Net::others(), others, "nobody else's container is touched");
}

#[test]
#[ignore = "it needs a Docker of its own: push a branch live/<name>"]
fn ten_thousand_lines_a_second_of_a_real_service_stay_within_the_ring() {
    let net = Net::laid();
    let Ready::Differs(file) = net.ready(&Act::Start("loud".to_owned()), None) else {
        panic!("the first start asks");
    };
    net.does(&Act::Start("loud".to_owned()), Some(&file));
    net.is("loud", Condition::Running);
    let log = Log::of_a_service(&net.docker, PROJECT, "loud", BEAT, || {}).unwrap();
    let last = || log.page().lines.last().map_or(0, |line| line.number);
    until("the first lines", || last() > 0);
    let before = last();
    std::thread::sleep(Duration::from_secs(20));
    let followed = last() - before;
    println!("lines followed in 20 s: {followed}");
    assert!(followed > 50_000, "{followed}");
    assert!(log.page().lines.len() <= MOST_LINES);
}
