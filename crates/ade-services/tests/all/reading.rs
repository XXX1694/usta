use std::path::Path;

use ade_core::Lack;
use ade_services::{Condition, Place, Port, Service};

use crate::pretend::Says;
use crate::support::{Kept, Shop, at};

const OPEN: &str = "0.0.0.0:9000->9000/tcp, [::]:9000->9000/tcp, 127.0.0.1:9001->9001/tcp";

fn named<'a>(services: &'a [Service], name: &str) -> &'a Service {
    services
        .iter()
        .find(|service| service.name == name)
        .unwrap()
}

fn port(published: u16, target: u16, is_open_to_the_network: bool) -> Port {
    Port {
        published,
        target,
        is_open_to_the_network,
    }
}

#[test]
fn own_services_stand_in_the_order_of_their_trouble_and_others_aside() {
    let shop = Shop::open();
    let elsewhere = Path::new("/nowhere/ledger");
    let other = |service, state, ports| Kept {
        service,
        state,
        status: "Up 2 days",
        ports,
        project: "ledger",
        dir: elsewhere,
    };
    let told = [
        shop.keeps("db", "running", "Up 2 days (healthy)").line(),
        shop.keeps("api", "exited", "Exited (3) 2 hours ago").line(),
        shop.keeps("worker", "running", "Up 5 minutes").line(),
        other("cache", "running", "127.0.0.1:6379->6379/tcp").line(),
        other("runner", "exited", "").line(),
        "{\"id\":\"7a\",\"name\":\"lonely\",\"state\":\"running\"}\n".to_owned(),
        "a line of tomorrow\n".to_owned(),
    ]
    .concat();
    let docker = at(shop
        .naming("db\nworker\napi\nmail\n", "db\nworker\napi\nmail\ndebug\n")
        .on(&["ps", "-a", "--no-trunc"], Says::printed(&told)));
    let seen = docker.look(&shop.place()).unwrap();

    let names: Vec<&str> = seen.services.iter().map(|it| it.name.as_str()).collect();
    assert_eq!(names, ["api", "db", "worker", "mail", "debug"]);
    assert_eq!(seen.services[0].condition, Condition::Failed(3));
    assert_eq!(seen.troubles(), 1);
    let (mail, debug) = (
        named(&seen.services, "mail"),
        named(&seen.services, "debug"),
    );
    assert!(!mail.is_made && !mail.is_on_demand && mail.condition == Condition::Stopped);
    assert!(debug.is_on_demand);
    let others: Vec<&str> = seen.others.iter().map(|it| it.name.as_str()).collect();
    assert_eq!(others, ["lonely", "cache", "runner"]);
    assert!(seen.others[1].is_up && !seen.others[2].is_up);
    assert_eq!(seen.others[1].ports, [port(6379, 6379, false)]);
    assert_eq!(seen.unread, None);
}

#[test]
fn what_docker_says_becomes_a_condition() {
    for (state, status, wanted) in [
        ("running", "Up 2 days (healthy)", Condition::Healthy),
        ("running", "Up 2 days", Condition::Running),
        (
            "running",
            "Up 2 seconds (health: starting)",
            Condition::Starting,
        ),
        ("running", "Up 2 days (unhealthy)", Condition::Unhealthy),
        (
            "restarting",
            "Restarting (1) 4 seconds ago",
            Condition::Restarting,
        ),
        ("exited", "Exited (0) 3 hours ago", Condition::Stopped),
        ("exited", "Exited (143) 3 hours ago", Condition::Stopped),
        ("exited", "Exited (3) 3 hours ago", Condition::Failed(3)),
        ("exited", "Exited (137) 3 hours ago", Condition::Failed(137)),
        ("created", "Created", Condition::Stopped),
        ("paused", "Up 3 minutes (Paused)", Condition::Paused),
        ("dead", "Dead", Condition::Dead),
        ("sleeping", "", Condition::Unknown("sleeping".to_owned())),
    ] {
        assert_eq!(Condition::of(state, status), wanted, "{state} {status}");
    }
    assert!(Condition::Unhealthy.is_trouble() && Condition::Unhealthy.is_up());
    assert!(!Condition::Running.is_trouble());
}

#[test]
fn a_port_that_the_network_sees_is_marked_once() {
    let shop = Shop::open();
    let files = Kept {
        ports: OPEN,
        ..shop.keeps("files", "running", "Up 2 days")
    };
    let many = Kept {
        ports: "[::1]:7000-7002->80-82/tcp, 6379/tcp, :::5433->5432/tcp, 10.0.0.4:53->53/udp",
        ..shop.keeps("many", "running", "Up 2 days")
    };
    let told = [files.line(), many.line()].concat();
    let docker = at(shop
        .naming("files\nmany\n", "")
        .on(&["ps"], Says::printed(&told)));
    let seen = docker.look(&shop.place()).unwrap();
    let files = named(&seen.services, "files");
    assert_eq!(
        files.ports,
        [port(9000, 9000, true), port(9001, 9001, false)]
    );
    assert_eq!(files.page().unwrap().page(), "http://localhost:9000");
    let many = named(&seen.services, "many");
    assert_eq!(
        many.ports,
        [
            port(7000, 80, false),
            port(7001, 81, false),
            port(7002, 82, false),
            port(5433, 5432, true),
            port(53, 53, true)
        ]
    );
    assert_eq!(many.ports[3].address(), "localhost:5433");
    assert!(!many.ports[3].is_a_page());
}

#[test]
fn a_copy_of_the_project_is_ours_and_a_name_in_the_file_makes_it_one() {
    let shop = Shop::open();
    let copy = shop.root.join("copies/Feature.X");
    std::fs::create_dir_all(&copy).unwrap();
    let there = |service, project| Kept {
        project,
        dir: &copy,
        ..shop.keeps(service, "running", "Up 2 days")
    };
    let told = [
        there("db", "featurex").line(),
        there("api", "harbor").line(),
    ]
    .concat();
    let docker = at(shop
        .naming("db\napi\n", "")
        .on(&["ps"], Says::printed(&told)));
    let place = Place::new(&shop.root, [copy.clone()]);
    let seen = docker.look(&place).unwrap();
    let told: Vec<(&str, bool, bool)> = seen
        .services
        .iter()
        .map(|it| (it.name.as_str(), it.copy.is_some(), it.is_made))
        .collect();
    assert_eq!(
        told,
        [
            ("api", false, true),
            ("db", true, true),
            ("db", false, false)
        ]
    );
    let alone = docker.look(&shop.place()).unwrap();
    assert_eq!(alone.others.len(), 2, "nobody told of the copy");
}

#[test]
fn a_file_that_cannot_be_read_says_why_and_hides_nothing() {
    let shop = Shop::open();
    let told = shop.keeps("db", "running", "Up 2 days").line();
    let wrong = "yaml: line 7: did not find expected key\nmore words\n";
    let docker = at(shop
        .docker()
        .on(&["compose", "config"], Says::failed(1, wrong))
        .on(&["ps"], Says::printed(&told)));
    let seen = docker.look(&shop.place()).unwrap();
    let why = "yaml: line 7: did not find expected key";
    assert_eq!(seen.unread.as_deref(), Some(why));
    assert_eq!(seen.services.len(), 1);

    std::fs::remove_file(shop.root.join("compose.yaml")).unwrap();
    let before = shop.pretend.calls().len();
    let seen = docker.look(&shop.place()).unwrap();
    assert_eq!((seen.unread, seen.services.len()), (None, 1));
    assert_eq!(
        shop.pretend.calls().len(),
        before + 1,
        "no file, no question"
    );
}

#[test]
fn a_docker_that_does_not_run_may_be_opened_when_it_is_the_one_of_the_app() {
    let shop = Shop::open();
    let off = "failed to connect to the docker API at unix:///x.sock: dial unix: no such file";
    for (context, is_opened) in [("desktop-linux\n", true), ("far-away\n", false)] {
        let docker = at(shop
            .docker()
            .on(&["ps"], Says::failed(1, off))
            .on(&["context", "show"], Says::printed(context)));
        assert_eq!(docker.look(&shop.place()), Err(Lack::NotRunning));
        let docker = docker.with_the_app(&shop.root);
        assert_eq!(docker.app_to_open().is_some(), is_opened, "{context}");
        let gone = docker.with_the_app(Path::new("/nowhere/Docker.app"));
        assert_eq!(gone.app_to_open(), None);
    }
}

#[test]
fn only_what_is_needed_is_asked() {
    let shop = Shop::open();
    let docker = at(shop.naming("db\n", "db\n").on(&["ps"], Says::silent()));
    docker.look(&shop.place()).unwrap();
    let calls = shop.pretend.calls();
    assert_eq!(calls.len(), 3);
    let form = calls[0].args.last().unwrap();
    for never in ["Env", ".Command", ".Labels", ".Mounts"] {
        assert!(!form.contains(never), "{never}");
    }
}
