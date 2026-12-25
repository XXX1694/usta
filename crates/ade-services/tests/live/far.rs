use std::fs;
use std::io::ErrorKind;
use std::net::TcpListener;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use ade_services::{Act, Docker, Lsof, Place, Ready};
use tempfile::TempDir;

use crate::asks;

const LEAK: &str = "usta-mark";
const SMALL: &str = "services:\n  db:\n    image: postgres:16-alpine\n    \
    labels: { usta-test: \"1\" }\n    command: sleep 3600\n";

fn was_knocked_at(door: &TcpListener) -> bool {
    std::thread::sleep(Duration::from_secs(1));
    match door.accept() {
        Ok(_) => true,
        Err(error) => {
            assert_eq!(error.kind(), ErrorKind::WouldBlock);
            false
        }
    }
}

fn plainly(root: &Path) {
    let mut compose = Command::new("docker");
    let compose = compose.args(["compose", "config", "--services"]);
    let _ = compose.env("LEAK", LEAK).current_dir(root).output();
}

#[test]
#[ignore = "it needs a Docker of its own: push a branch live/<name>"]
fn a_file_that_reaches_out_is_not_followed_before_the_answer() {
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    door.set_nonblocking(true).unwrap();
    let port = door.local_addr().unwrap().port();
    let room = TempDir::new().unwrap();
    for (kind, address) in [
        ("git", format!("https://127.0.0.1:{port}/${{LEAK}}.git")),
        ("oci", format!("oci://127.0.0.1:{port}/${{LEAK}}:latest")),
    ] {
        let root = room.path().join(kind);
        fs::create_dir_all(&root).unwrap();
        let file = format!("include:\n  - {address}\nservices: {{}}\n");
        fs::write(root.join("compose.yaml"), file).unwrap();
        let docker = Docker::locate().unwrap();
        let place = Place::new(&root, []);
        let seen = docker.look(&place).unwrap();
        let ready = docker.prepare(&Act::StartAll, &place, |_| true, None);
        println!("{kind}: {:?} {ready:?}", seen.unread);
        assert!(!was_knocked_at(&door), "{kind} was followed");
        assert!(!matches!(ready, Ok(Ready::Goes(_))), "{kind} starts");
        plainly(&root);
        println!("{kind} without the care: knocked {}", was_knocked_at(&door));
    }
}

#[test]
#[ignore = "it needs a Docker of its own: push a branch live/<name>"]
fn two_folders_of_one_name_do_not_take_each_others_containers() {
    let room = TempDir::new().unwrap();
    let roots = ["a", "b"].map(|side| room.path().join(side).join("usta-test-twin"));
    for root in &roots {
        fs::create_dir_all(root).unwrap();
        fs::write(root.join("compose.yaml"), SMALL).unwrap();
    }
    let [ours, theirs] = roots.map(|root| root.canonicalize().unwrap());
    let up = format!("cd '{}' && docker compose up -d", theirs.display());
    asks("/bin/sh", &["-c", &up]);
    let id = || asks("docker", &["ps", "-q", "--filter", "name=usta-test-twin"]);
    let before = id();
    let docker = Docker::locate().unwrap();
    let docker = docker
        .as_in_the_terminal(Path::new("/bin/bash"), &ours)
        .unwrap();
    let place = Place::new(&ours, []);
    for act in [Act::Start("db".to_owned()), Act::StartAll, Act::StopAll] {
        let ready = docker.prepare(&act, &place, |_| true, Lsof::locate().as_ref());
        println!("{ready:?}");
        let Ok(Ready::NameIsTaken { project, folder }) = ready else {
            panic!("{act:?} goes");
        };
        assert_eq!(
            (project.as_str(), folder),
            ("usta-test-twin", Some(theirs.clone()))
        );
    }
    assert_eq!(id(), before);
    let down = format!("cd '{}' && docker compose down -v", theirs.display());
    asks("/bin/sh", &["-c", &down]);
}

#[test]
#[ignore = "it needs a Docker of its own: push a branch live/<name>"]
fn a_file_that_reaches_out_later_is_not_followed_by_a_stop() {
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    door.set_nonblocking(true).unwrap();
    let port = door.local_addr().unwrap().port();
    let room = TempDir::new().unwrap();
    let root = room.path().join("usta-test-later");
    fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let file = root.join("compose.yaml");
    fs::write(&file, SMALL).unwrap();
    let up = format!("cd '{}' && docker compose up -d", root.display());
    asks("/bin/sh", &["-c", &up]);

    let docker = Docker::locate().unwrap();
    let place = Place::new(&root, []);
    let seen = docker.look(&place).unwrap();
    let db = seen.services.iter().find(|it| it.name == "db").unwrap();
    let far = format!("include:\n  - https://127.0.0.1:{port}/${{LEAK}}.git\n{SMALL}");
    fs::write(&file, far).unwrap();
    for act in [
        Act::Stop(db.clone()),
        Act::Restart(db.clone()),
        Act::Shell(db.clone()),
    ] {
        let ready = docker.prepare(&act, &place, |_| false, None).unwrap();
        let Ready::Goes(order) = ready else {
            panic!("{act:?}: {ready:?}");
        };
        let mut shell = Command::new("/bin/sh");
        let shell = shell.args(["-c", &order.line]).env("LEAK", LEAK);
        let said = shell.current_dir(&order.folder).output().unwrap();
        println!("{act:?}: {}", String::from_utf8_lossy(&said.stderr));
        assert!(!was_knocked_at(&door), "{act:?} followed it");
    }
    let mut plain = Command::new("docker");
    let plain = plain.args(["compose", "stop", "--", "db"]);
    let _ = plain.env("LEAK", LEAK).current_dir(&root).output();
    println!("without the care: knocked {}", was_knocked_at(&door));

    fs::write(&file, SMALL).unwrap();
    let down = format!("cd '{}' && docker compose down -v", root.display());
    asks("/bin/sh", &["-c", &down]);
}
