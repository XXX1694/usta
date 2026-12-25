use std::env;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_core::{Environment, Flow, Lack, Piece, Program, ProgramError, find_program};

use crate::container::{Container, FORM, containers_in};
use crate::place::{Place, compose_file};
use crate::seen::{Names, Seen};

const NAME: &str = "docker";
const OPENER: &str = "/usr/bin/open";
const APP: &str = "/Applications/Docker.app";
const IN_THE_APP: &str = "Contents/Resources/bin";
const AT_HOME: &str = ".docker/bin";
const CONTEXTS_OF_THE_APP: [&str; 2] = ["desktop-linux", "default"];
const QUICK: Duration = Duration::from_secs(20);
const CHANGES: [&str; 10] = [
    "create",
    "start",
    "die",
    "stop",
    "restart",
    "pause",
    "unpause",
    "rename",
    "destroy",
    "health_status",
];
const TAIL: &str = "200";
const BEGINS_AN_EVENT: u8 = b'{';
const FROM_FAR: [&str; 2] = [
    "COMPOSE_EXPERIMENTAL_GIT_REMOTE",
    "COMPOSE_EXPERIMENTAL_OCI_REMOTE",
];
const OFF: &str = "0";
const ENV: &str = "/usr/bin/env";
const WARNS: &str = "level=warning";

#[derive(Clone, Debug)]
pub struct Docker {
    program: Program,
    app: PathBuf,
    opener: Program,
}

pub(crate) fn told_to_stay_near() -> impl Iterator<Item = String> {
    let told = FROM_FAR.iter().map(|name| format!("{name}={OFF}"));
    std::iter::once(ENV.to_owned()).chain(told)
}

impl Docker {
    pub fn locate() -> Option<Self> {
        let app = PathBuf::from(APP);
        let home = env::home_dir().map(|home| home.join(AT_HOME));
        let aside: Vec<PathBuf> = home.into_iter().chain([app.join(IN_THE_APP)]).collect();
        let path = find_program(NAME, &[]).or_else(|| find_program(NAME, &aside))?;
        Some(Self::at(Program::at(path)))
    }

    pub fn at(program: Program) -> Self {
        let program = program.unattended();
        let program = FROM_FAR
            .iter()
            .fold(program, |program, name| program.told(name, OFF));
        Self {
            program,
            app: PathBuf::from(APP),
            opener: Program::at(OPENER),
        }
    }

    pub(crate) fn program(&self) -> &Program {
        &self.program
    }

    pub fn as_in_the_terminal(mut self, shell: &Path, folder: &Path) -> Result<Self, Lack> {
        let environment = Environment::of_the_terminal(shell, folder, QUICK)?;
        self.program = self.program.within(environment);
        Ok(self)
    }

    #[must_use]
    pub fn with_the_app(mut self, app: &Path) -> Self {
        app.clone_into(&mut self.app);
        self
    }

    #[must_use]
    pub fn opened_by(mut self, opener: Program) -> Self {
        self.opener = opener;
        self
    }

    pub fn open_its_app(&self) -> Result<(), Lack> {
        let app = self.app.to_string_lossy();
        self.opener.asked(&["-a", &app], QUICK).map(drop)
    }

    pub fn look(&self, place: &Place) -> Result<Seen, Lack> {
        let place = place.as_the_disk_names_it();
        let containers = self.containers()?;
        Ok(Seen::of(&place, containers, self.names(place.root())?))
    }

    pub fn containers(&self) -> Result<Vec<Container>, Lack> {
        let words = ["ps", "-a", "--no-trunc", "--format", FORM];
        let answer = self.program.asked(&words, QUICK)?;
        Ok(containers_in(&answer.text()))
    }

    fn names(&self, root: &Path) -> Result<Result<Names, String>, Lack> {
        if compose_file(root).is_none() {
            return Ok(Ok(Names::default()));
        }
        let here = self.program.clone().in_folder(root);
        let usual = match here.asked(&["compose", "config", "--services"], QUICK) {
            Ok(answer) => names_in(&answer.text()),
            Err(Lack::Said(why)) => return Ok(Err(first_complaint(&why))),
            Err(lack) => return Err(lack),
        };
        let every = ["compose", "--profile", "*", "config", "--services"];
        let every = here.asked(&every, QUICK).map(|answer| answer.text());
        let mut on_demand = names_in(&every.unwrap_or_default());
        on_demand.retain(|name| !usual.contains(name));
        Ok(Ok(Names { usual, on_demand }))
    }

    pub fn app_to_open(&self) -> Option<&Path> {
        if !self.app.is_dir() {
            return None;
        }
        let context = self.program.asked(&["context", "show"], QUICK).ok()?;
        let context = context.text();
        CONTEXTS_OF_THE_APP
            .contains(&context.trim())
            .then_some(self.app.as_path())
    }

    pub(crate) fn changes(
        &self,
        mut hears: impl FnMut(Piece<'_>) + Send + 'static,
    ) -> Result<Flow, ProgramError> {
        let mut words = vec!["events".to_owned()];
        let filters = CHANGES.iter().map(|change| format!("event={change}"));
        for filter in ["type=container".to_owned()].into_iter().chain(filters) {
            words.extend(["--filter".to_owned(), filter]);
        }
        words.extend(["--format", "json"].map(str::to_owned));
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        self.program.flows(&words, move |piece| match piece {
            Piece::Said(said) if !said.contains(&BEGINS_AN_EVENT) => {}
            piece => hears(piece),
        })
    }

    pub(crate) fn log(
        &self,
        project: &str,
        service: &str,
        hears: impl FnMut(Piece<'_>) + Send + 'static,
    ) -> Result<Flow, ProgramError> {
        let words = [
            "compose",
            "-p",
            project,
            "logs",
            "-f",
            "--tail",
            TAIL,
            "--no-color",
            "--no-log-prefix",
            "--",
            service,
        ];
        self.program.flows(&words, hears)
    }
}

fn names_in(printed: &str) -> Vec<String> {
    let lines = printed.lines().map(str::trim);
    lines
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

pub(crate) fn first_complaint(why: &str) -> String {
    let mut lines = why.lines().filter(|line| !line.contains(WARNS));
    let first = lines.find(|line| !line.trim().is_empty());
    first
        .or_else(|| why.lines().next())
        .unwrap_or_default()
        .to_owned()
}
