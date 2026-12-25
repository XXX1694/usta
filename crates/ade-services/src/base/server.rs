use std::path::Path;
use std::time::Duration;

use ade_core::{Engine, Lack};

use super::Trouble;
use crate::container::Container;
use crate::docker::{Docker, first_complaint};

const PATIENCE: Duration = Duration::from_secs(180);
const POSTGRES: &str = include_str!("postgres.sh");
const MYSQL: &str = include_str!("mysql.sh");
const CALLED: &str = "usta";
const OURS: &str = "ours";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verb {
    Make,
    Keep,
    Drop,
}

impl Verb {
    fn word(self) -> &'static str {
        match self {
            Verb::Make => "make",
            Verb::Keep => "keep",
            Verb::Drop => "drop",
        }
    }
}

pub(crate) struct Wish<'a> {
    pub(crate) verb: Verb,
    pub(crate) engine: Engine,
    pub(crate) service: &'a str,
    pub(crate) base: &'a str,
    pub(crate) own: &'a str,
    pub(crate) who: &'a str,
    pub(crate) is_ours: bool,
}

fn told(lack: Lack, name: &str) -> Trouble {
    match lack {
        Lack::NoProgram => Trouble::NoDocker,
        Lack::NotRunning => Trouble::DockerSleeps,
        Lack::Said(why) => Trouble::Said {
            name: name.to_owned(),
            why: first_complaint(&why),
        },
        other => Trouble::Said {
            name: name.to_owned(),
            why: other.to_string(),
        },
    }
}

fn stands(containers: Vec<Container>, root: &Path, service: &str) -> Option<Container> {
    let whole = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_owned());
    let root = whole(root);
    containers.into_iter().find(|container| {
        let is_here = container
            .dir
            .as_deref()
            .is_some_and(|dir| whole(dir) == root);
        let is_it = container.service.as_deref() == Some(service);
        is_here && is_it && !container.runs_once && container.condition.is_up()
    })
}

pub(crate) fn asks(docker: &Docker, root: &Path, wish: &Wish<'_>) -> Result<(), Trouble> {
    let containers = docker.containers().map_err(|lack| told(lack, wish.own))?;
    let Some(container) = stands(containers, root, wish.service) else {
        return Err(Trouble::ServiceSleeps {
            service: wish.service.to_owned(),
        });
    };
    let script = match wish.engine {
        Engine::Postgres => POSTGRES,
        Engine::Mysql => MYSQL,
    };
    let ours = if wish.is_ours { OURS } else { "" };
    let words = [
        "exec",
        &container.id,
        "sh",
        "-c",
        script,
        CALLED,
        wish.verb.word(),
        wish.base,
        wish.own,
        wish.who,
        ours,
    ];
    let answer = docker.program().asked(&words, PATIENCE);
    let answer = answer.map_err(|lack| told(lack, wish.own))?.text();
    match answer.lines().last().map(str::trim) {
        Some("made" | "kept" | "empty" | "gone") => Ok(()),
        Some("strange") => Err(Trouble::Strange {
            name: wish.own.to_owned(),
        }),
        _ => Err(Trouble::Said {
            name: wish.own.to_owned(),
            why: answer,
        }),
    }
}
