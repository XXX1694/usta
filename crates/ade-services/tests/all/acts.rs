use std::fs;
use std::path::{Path, PathBuf};

use ade_core::{Lack, Program};
use ade_services::{
    Act, Blueprint, Danger, Docker, Holder, Lsof, Ready, Service, Taken, port_that_was_taken,
    reason_in,
};

use crate::pretend::{Says, Tool};
use crate::support::{Kept, Shop, at};

const WHOLE: &str = r#"{
  "name": "harbor",
  "services": {
    "db": {
      "environment": { "POSTGRES_PASSWORD": "USTA_LEAK_7f3a_db" },
      "ports": [{ "host_ip": "127.0.0.1", "target": 5432, "published": "5433", "protocol": "tcp" }]
    },
    "web": {
      "depends_on": { "db": { "condition": "service_healthy", "required": true } },
      "ports": [{ "target": 80, "published": "8080-8081", "protocol": "tcp" }]
    },
    "debug": { "profiles": ["debug"], "ports": [{ "target": 9229, "published": "9229" }] }
  }
}"#;
const PRINTS: &str = "db 8965\ndebug d111\nweb 647d\n";

fn with_a_file(shop: &Shop, whole: &str, listed: &str) -> Tool {
    shop.docker()
        .on(&["ps"], Says::printed(listed))
        .on(
            &["compose", "config", "--services"],
            Says::printed("db\nweb\n"),
        )
        .on(
            &["compose", "--profile", "*", "config", "--services"],
            Says::printed("db\nweb\ndebug\n"),
        )
        .on(
            &["compose", "--profile", "*", "config", "--format", "json"],
            Says::printed(whole),
        )
        .on(
            &["compose", "--profile", "*", "config", "--hash"],
            Says::printed(PRINTS),
        )
}

fn line_of(ready: Result<Ready, Lack>) -> String {
    match ready.unwrap() {
        Ready::Goes(order) => {
            let (program, words) = order.line.split_once(' ').unwrap();
            assert!(program.ends_with("/docker"), "{program}");
            words.to_owned()
        }
        other => panic!("it should go: {other:?}"),
    }
}

fn started(shop: &Shop, docker: &Docker, name: &str) -> Result<Ready, Lack> {
    docker.prepare(&Act::Start(name.to_owned()), &shop.place(), |_| true, None)
}

#[test]
fn a_service_starts_as_it_was_or_is_made_anew() {
    let shop = Shop::open();
    let same = shop.keeps("db", "exited", "Exited (0) now").line();
    let old = same.replace("8965", "0000");
    for (listed, wanted) in [
        (same.as_str(), "compose start db"),
        (old.as_str(), "compose up -d db"),
        ("", "compose up -d db"),
    ] {
        let docker = at(with_a_file(&shop, WHOLE, listed));
        assert_eq!(line_of(started(&shop, &docker, "db")), wanted);
    }
    let docker = at(with_a_file(&shop, WHOLE, ""));
    let all = docker.prepare(&Act::StartAll, &shop.place(), |_| true, None);
    let Ok(Ready::Goes(order)) = &all else {
        panic!("{all:?}");
    };
    assert_eq!(order.folder, shop.root);
    assert_eq!(line_of(all), "compose up -d");
    assert_eq!(started(&shop, &docker, "nobody"), Ok(Ready::IsGone));
}

#[test]
fn nothing_starts_before_the_file_is_allowed_and_stop_always_works() {
    let shop = Shop::open();
    let running = shop.keeps("db", "running", "Up 1 day").line();
    let docker = at(with_a_file(&shop, WHOLE, &running));
    let act = Act::Start("web".to_owned());
    let refused = docker.prepare(&act, &shop.place(), |_| false, None);
    let Ok(Ready::Differs(blueprint)) = refused else {
        panic!("{refused:?}");
    };
    let names: Vec<&str> = blueprint.plans.iter().map(|plan| &*plan.name).collect();
    assert_eq!(names, ["db", "web", "debug"]);
    assert!(!format!("{blueprint:?}").contains("USTA_LEAK"));

    let seen = docker.look(&shop.place()).unwrap();
    let db = seen.services.iter().find(|it| it.name == "db").unwrap();
    for (act, wanted) in [
        (Act::Stop(db.clone()), "compose -p harbor stop db"),
        (Act::Restart(db.clone()), "compose -p harbor restart db"),
        (Act::Shell(db.clone()), "compose -p harbor exec db sh"),
        (Act::StopAll, "compose stop"),
    ] {
        let ready = docker.prepare(&act, &shop.place(), |_| false, None);
        assert_eq!(line_of(ready), wanted);
    }
    let gone = Service {
        name: "mail".to_owned(),
        ..db.clone()
    };
    let gone = docker.prepare(&Act::Stop(gone), &shop.place(), |_| true, None);
    assert_eq!(gone, Ok(Ready::IsGone));
}

#[test]
fn every_change_of_the_file_and_of_what_it_reads_has_another_print() {
    let shop = Shop::open();
    let print = |whole: &str| -> Blueprint {
        let docker = at(with_a_file(&shop, whole, ""));
        docker.blueprint(&shop.root).unwrap().unwrap()
    };
    let before = print(WHOLE);
    assert_eq!(print(WHOLE), before);
    for (was, is) in [
        ("\"8080-8081\"", "\"8088\""),
        ("USTA_LEAK_7f3a_db", "from-another-env-file"),
        ("\"debug\": {", "\"included\": {}, \"debug\": {"),
    ] {
        let after = print(&WHOLE.replacen(was, is, 1));
        assert_ne!(after.print, before.print, "{was}");
    }
}

#[test]
fn a_taken_port_names_its_holder_and_nothing_goes() {
    let shop = Shop::open();
    let other = Kept {
        service: "store",
        state: "running",
        status: "Up 2 days",
        ports: "127.0.0.1:5433->5432/tcp",
        project: "ledger",
        dir: Path::new("/nowhere/ledger"),
    };
    let docker = at(with_a_file(&shop, WHOLE, &other.line()));
    let taken = |service: &str, port, holder| {
        Ok(Ready::PortIsTaken {
            service: service.to_owned(),
            port,
            taken: Taken::By(holder),
        })
    };
    let store = Holder::Service {
        name: "store".to_owned(),
        project: Some("ledger".to_owned()),
    };
    let needs_it_too = started(&shop, &docker, "web");
    assert_eq!(needs_it_too, taken("db", 5433, store.clone()));
    assert_eq!(started(&shop, &docker, "db"), taken("db", 5433, store));

    let tool = shop.pretend.tool("lsof");
    let tool = tool
        .on(
            &["+c", "0", "-nP", "-iTCP:8081"],
            Says::printed("p42\ncnode\n"),
        )
        .on(&[], Says::failed(1, ""));
    let lsof = Lsof::at(Program::at(tool.ready()));
    let docker = at(with_a_file(&shop, WHOLE, ""));
    let act = Act::Start("web".to_owned());
    let node = Holder::Program {
        name: "node".to_owned(),
        process: 42,
    };
    let held = docker.prepare(&act, &shop.place(), |_| true, Some(&lsof));
    assert_eq!(held, taken("web", 8081, node));
    let free = docker.prepare(
        &Act::Start("db".into()),
        &shop.place(),
        |_| true,
        Some(&lsof),
    );
    assert_eq!(line_of(free), "compose up -d db");
}

#[test]
fn what_is_dangerous_in_a_file_is_found() {
    let shop = Shop::open();
    let inside = shop.root.join("data");
    fs::create_dir_all(&inside).unwrap();
    let whole = serde_json::json!({
        "services": {
            "calm": {
                "volumes": [
                    { "type": "bind", "source": inside, "target": "/data" },
                    { "type": "volume", "source": "kept", "target": "/kept" }
                ]
            },
            "worker": { "volumes": [
                { "type": "bind", "source": "/var/run/docker.sock", "target": "/s" }
            ] },
            "db": { "volumes": [{ "type": "bind", "source": "/Users/anya", "target": "/h" }] },
            "sly": { "volumes": [{ "type": "volume", "source": "far", "target": "/h" }] },
            "keys": { "secrets": [{ "source": "id" }] },
            "api": { "privileged": true, "network_mode": "host" },
            "net": { "cap_add": ["NET_ADMIN"] },
            "own": { "provider": { "type": "fetcher" } }
        },
        "volumes": {
            "kept": {},
            "far": { "driver_opts": { "type": "none", "o": "bind", "device": "/etc" } }
        },
        "secrets": { "id": { "file": "/Users/anya/.ssh/id_ed25519" } }
    });
    let docker = at(with_a_file(&shop, &whole.to_string(), ""));
    let blueprint = docker.blueprint(&shop.root).unwrap().unwrap();
    let dangers = |name: &str| blueprint.plan(name).unwrap().dangers.clone();
    let outside = |folder: &str| vec![Danger::SeesOutside(PathBuf::from(folder))];
    assert!(dangers("calm").is_empty());
    let socket = Danger::ControlsDocker(PathBuf::from("/var/run/docker.sock"));
    assert_eq!(dangers("worker"), [socket]);
    assert_eq!(dangers("db"), outside("/Users/anya"));
    assert_eq!(dangers("sly"), outside("/etc"));
    assert_eq!(dangers("keys"), outside("/Users/anya/.ssh/id_ed25519"));
    let api = [Danger::HasFullRights, Danger::SharesTheNetwork];
    assert_eq!(dangers("api"), api);
    assert_eq!(dangers("net"), [Danger::HasFullRights]);
    assert_eq!(dangers("own"), [Danger::RunsHere("fetcher".to_owned())]);
}

#[test]
fn a_file_that_is_wrong_says_why_and_nothing_goes() {
    let shop = Shop::open();
    let docker = at(shop.docker().on(&["ps"], Says::silent()).on(
        &["compose"],
        Says::failed(1, "yaml: line 3: mapping values"),
    ));
    let told = started(&shop, &docker, "db");
    assert_eq!(
        told,
        Ok(Ready::Unread("yaml: line 3: mapping values".into()))
    );
}

#[test]
fn the_words_of_docker_about_a_port_and_an_error_are_understood() {
    let taken = " Container harbor-db-1  Starting\n\
        Error response from daemon: failed to set up container networking: driver failed \
        programming external connectivity: Bind for 127.0.0.1:48010 failed: port is already \
        allocated\n";
    assert_eq!(port_that_was_taken(taken), Some(48010));
    let other = "ports are not available: exposing port TCP 0.0.0.0:5433 -> 127.0.0.1:0: \
        listen tcp 0.0.0.0:5433: bind: address already in use";
    assert_eq!(port_that_was_taken(other), Some(5433));
    assert_eq!(port_that_was_taken("Container started 127.0.0.1:80"), None);
    let told = "pulling\nError response from daemon: no such image: shop:9\n\nView a summary\n";
    let reason = "Error response from daemon: no such image: shop:9";
    assert_eq!(reason_in(told).as_deref(), Some(reason));
    assert_eq!(reason_in("\n \n"), None);
    assert_eq!(reason_in("only this\n").as_deref(), Some("only this"));
}
