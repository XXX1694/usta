use std::path::Path;
use std::time::Duration;

use ade_core::{Base, Engine, Lack};

use super::Trouble;
use super::record::Own;
use crate::container::Container;
use crate::docker::{Docker, first_complaint};

const PATIENCE: Duration = Duration::from_secs(180);
pub(crate) const LARGEST: u64 = 500 * 1024 * 1024;
const BOUNDED: &str = include_str!("bounded.sh");
const POSTGRES: &str = include_str!("postgres.sh");
const MYSQL: &str = include_str!("mysql.sh");
const CALLED: &str = "usta";
const LOOK: &str = "look";
const MAKE: &str = "make";
const DROP: &str = "drop";

pub(crate) struct Look {
    pub(crate) stands: bool,
    pub(crate) size: u64,
}

pub(crate) struct Server<'a> {
    docker: &'a Docker,
    container: String,
    script: &'static str,
    base: &'a str,
    own: &'a str,
}

fn told(lack: Lack, name: &str) -> Trouble {
    match lack {
        Lack::Said(why) => Trouble::Said {
            name: name.to_owned(),
            why: first_complaint(&why),
        },
        other => Trouble::Docker(other),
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

fn seen(line: &str) -> Option<Look> {
    let (state, size) = line.split_once(' ')?;
    let stands = match state {
        "stands" => true,
        "free" => false,
        _ => return None,
    };
    let size = size.trim().parse().ok()?;
    Some(Look { stands, size })
}

impl<'a> Server<'a> {
    pub(crate) fn finds(docker: &'a Docker, root: &Path, own: &'a Own) -> Result<Self, Trouble> {
        let (engine, service, base) = match &own.base {
            Base::Server {
                engine,
                service,
                name,
                ..
            } => (*engine, service, name),
            Base::File { path } => {
                return Err(Trouble::Strange { name: path.clone() });
            }
        };
        let containers = docker.containers().map_err(|lack| told(lack, &own.name))?;
        let Some(container) = stands(containers, root, service) else {
            return Err(Trouble::ServiceSleeps {
                service: service.clone(),
            });
        };
        Ok(Self {
            docker,
            container: container.id,
            script: match engine {
                Engine::Postgres => POSTGRES,
                Engine::Mysql => MYSQL,
            },
            base,
            own: &own.name,
        })
    }

    fn asks<T>(
        &self,
        verb: &str,
        who: &str,
        read: impl FnOnce(&str) -> Option<T>,
    ) -> Result<T, Trouble> {
        let words = [
            "exec",
            &self.container,
            "sh",
            "-c",
            BOUNDED,
            CALLED,
            self.script,
            verb,
            self.base,
            self.own,
            who,
        ];
        let answer = self.docker.program().asked(&words, PATIENCE);
        let answer = answer.map_err(|lack| told(lack, self.own))?.text();
        let last = answer.lines().last().unwrap_or_default().trim();
        read(last).ok_or_else(|| Trouble::Said {
            name: self.own.to_owned(),
            why: answer.clone(),
        })
    }

    pub(crate) fn looks(&self) -> Result<Look, Trouble> {
        self.asks(LOOK, "", seen)
    }

    pub(crate) fn makes(&self, who: &str) -> Result<(), Trouble> {
        self.asks(MAKE, who, |last| (last == "made").then_some(()))
    }

    pub(crate) fn drops(&self) -> Result<(), Trouble> {
        self.asks(DROP, "", |last| (last == "gone").then_some(()))
    }
}
