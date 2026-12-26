#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ade_services::Docker;

use crate::broke::{Talk, culprit, seek};

const COMPOSE: &str = include_str!("../fixtures/named_volume.yaml");
const PROJECT: &str = "usta-test-harbor";
const NAMED: &str = "usta-test-harbor-pgdata";
const FAR: &str = "usta-test-harbor-ledger";
const SHIPS: &str = "Aral\nBalkhash";
const BY_HAND: &str = "-p usta-apart-by-hand down --volumes --remove-orphans --rmi local";
const CLEARS: [&str; 3] = [
    "docker ps --all --quiet --filter label=usta-test | xargs -r docker rm --force --volumes",
    "docker network ls --quiet --filter label=usta-test | xargs -r docker network rm",
    "docker volume ls --quiet --filter label=usta-test | xargs -r docker volume rm",
];
const LEFT: &str = "docker ps --all --quiet --filter label=usta-test; \
                    docker network ls --quiet --filter label=usta-test; \
                    docker volume ls --quiet --filter label=usta-test";

fn asks(folder: &Path, line: &str) -> String {
    let mut shell = Command::new("/bin/sh");
    let told = shell.args(["-c", line]).current_dir(folder).output();
    let told = told.unwrap();
    let complaint = String::from_utf8_lossy(&told.stderr).into_owned();
    assert!(told.status.success(), "{line}: {complaint}");
    String::from_utf8_lossy(&told.stdout).trim().to_owned()
}

fn lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    lines.sort_unstable();
    lines
}

struct Harbor {
    folder: PathBuf,
}

impl Harbor {
    fn with_two_volumes_and_nothing_that_runs(folder: &Path) -> Self {
        let harbor = Self {
            folder: folder.to_owned(),
        };
        let compose = format!("docker compose -p {PROJECT}");
        harbor.asks(&format!("docker volume create --label usta-test=1 {FAR}"));
        harbor.asks(&format!("{compose} up -d"));
        harbor.asks(&format!(
            "{compose} exec -T db sh -c 'echo Aral > /data/ships; echo Balkhash > /ledger/ships'"
        ));
        harbor.asks(&format!("{compose} rm --stop --force --volumes"));
        harbor.asks(&format!("{compose} down"));
        harbor
    }

    fn asks(&self, line: &str) -> String {
        asks(&self.folder, line)
    }

    fn volumes(&self) -> Vec<String> {
        lines(&self.asks("docker volume ls --quiet"))
    }

    fn reads(&self, files: &str) -> String {
        self.asks(&format!(
            "docker run --rm --label usta-test=1 -v {NAMED}:/data:ro -v {FAR}:/ledger:ro \
             alpine:3.22 cat {files}"
        ))
    }

    fn ships(&self) -> String {
        self.reads("/data/ships /ledger/ships")
    }
}

impl Drop for Harbor {
    fn drop(&mut self) {
        for line in CLEARS {
            let _ = Command::new("/bin/sh").args(["-c", line]).status();
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "it needs a Docker of its own: push a branch live/<name>"]
async fn a_volume_with_a_name_of_its_own_outlives_the_search() {
    let mut talk = Talk::new();
    talk.write("compose.yaml", COMPOSE);
    talk.turns(5);
    let harbor = Harbor::with_two_volumes_and_nothing_that_runs(talk.folder.path());
    let before = harbor.volumes();
    println!("Compose {}", harbor.asks("docker compose version --short"));
    println!("before: {before:?}, {:?}", harbor.ships());

    let quest = talk.quest("test ! -e total.txt").beside(Docker::locate());
    let met = quest.survey().unwrap().bases.into_iter();
    let met: Vec<String> = met.map(|met| met.name).collect();
    println!("named to the person: {met:?}");
    assert_eq!(met, [FAR, NAMED]);
    let heard = seek(quest).await;
    assert_eq!(culprit(&heard).turns[0].message.note, "Message 5");
    println!("after a check without Docker: {:?}", harbor.volumes());
    assert_eq!(harbor.volumes(), before);
    assert_eq!(harbor.ships(), SHIPS);

    let seen = talk.home.path().join("seen");
    let run = format!(
        "docker compose up -d && \
         docker compose exec -T db sh -c 'echo old code >> /data/visits' && \
         docker volume ls --quiet > '{}' && test ! -e total.txt",
        seen.display()
    );
    let heard = seek(talk.quest(&run)).await;
    assert_eq!(culprit(&heard).turns[0].message.note, "Message 5");
    let during = lines(&fs::read_to_string(&seen).unwrap());
    println!("during a check with Docker: {during:?}");
    assert_eq!(during.len(), before.len() + 2, "a cache and a nameless one");
    println!("after it: {:?}, {:?}", harbor.volumes(), harbor.ships());
    assert_eq!(harbor.volumes(), before);
    assert_eq!(harbor.ships(), SHIPS);
    assert!(harbor.reads("/data/visits").starts_with("old code"));
    let left =
        harbor.asks("docker ps --all --quiet; docker network ls --filter label=usta-test -q");
    assert_eq!(left, "", "containers and networks of the copy");

    for with in ["", "-f compose.yaml "] {
        let line = format!("docker compose {with}{BY_HAND}");
        harbor.asks(&line);
        let is_there = harbor.volumes().contains(&NAMED.to_owned());
        println!("{line}\n  {NAMED} is there: {is_there}");
    }
    drop(harbor);
    assert_eq!(asks(talk.home.path(), LEFT), "");
}
