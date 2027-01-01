mod card;
mod card_view;
mod connect;
mod counting;
mod errand;
mod ground;
mod page;
mod row;
mod sign;
mod tools;
mod weights;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::forge::Kind;
use ade_core::{Lack, Program, ProjectId, find_program, time};
use ade_services::{Docker, Known, McpServer, McpServers};
use chrono::{DateTime, Utc};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Task};
use serde_json::Value;

use crate::cockpit::Person;
use crate::forge::page_of_the_program;
use crate::tokens::services::ANSWER_COMES;

pub(crate) use connect::{connect, sign_in};
pub use ground::Ground;
pub(crate) use ground::warning_of;
pub(crate) use page::{check_in, connections};
pub(crate) use sign::sign;
pub(crate) use tools::weight_of_usta;
pub(crate) use weights::weigh_in;
pub use weights::{Weighed, Weights};

const PERSON: &str = "anya";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    GitHub,
    GitLab,
    Docker,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reach {
    Connected(String),
    Runs,
    Lacks(Lack),
}

#[derive(Clone, Default)]
pub struct Tools {
    pub claude: Option<Program>,
    pub github: Option<Program>,
    pub gitlab: Option<Program>,
    pub docker: Option<Docker>,
}

#[derive(Clone, Debug)]
pub struct Around {
    pub claude: String,
    pub shell: PathBuf,
    pub root: PathBuf,
}

pub type FindsTools = Arc<dyn Fn(&Around) -> Tools + Send + Sync>;

#[derive(Clone, Debug)]
pub struct Checked {
    pub at: DateTime<Utc>,
    pub servers: Result<Arc<McpServers>, Lack>,
    pub ground: Option<Arc<Ground>>,
}

#[derive(Default)]
pub struct Connections {
    finds: Option<FindsTools>,
    chosen: Option<ProjectId>,
    checked: HashMap<ProjectId, Checked>,
    unfolded: HashSet<(ProjectId, String)>,
    tools: HashMap<Tool, Reach>,
    checking: Option<(ProjectId, Task<()>)>,
    looking: Option<Task<()>>,
    weights: Weights,
}

impl Tool {
    pub const ALL: [Tool; 3] = [Tool::GitHub, Tool::GitLab, Tool::Docker];

    pub fn name(self) -> &'static str {
        match self {
            Tool::GitHub => "GitHub",
            Tool::GitLab => "GitLab",
            Tool::Docker => "Docker",
        }
    }

    fn program(self) -> &'static str {
        match self {
            Tool::GitHub => "gh",
            Tool::GitLab => "glab",
            Tool::Docker => "docker",
        }
    }

    fn kind(self) -> Option<Kind> {
        match self {
            Tool::GitHub => Some(Kind::GitHub),
            Tool::GitLab => Some(Kind::GitLab),
            Tool::Docker => None,
        }
    }

    fn is_installed_from(self) -> &'static str {
        match self {
            Tool::GitHub => page_of_the_program(Kind::GitHub),
            Tool::GitLab => page_of_the_program(Kind::GitLab),
            Tool::Docker => "https://docs.docker.com/desktop/setup/install/mac-install/",
        }
    }
}

impl Tools {
    fn on_this_mac(around: &Around) -> Self {
        let Around {
            claude,
            shell,
            root,
        } = around;
        let known = |program: Program| program.as_in_the_terminal(shell);
        let at = |name: &str| find_program(name, &[]).map(Program::at).map(known);
        Self {
            claude: match claude.contains('/') {
                true => Some(known(Program::at(claude))),
                false => at(claude),
            },
            github: at(Tool::GitHub.program()),
            gitlab: at(Tool::GitLab.program()),
            docker: Docker::locate().map(|docker| {
                let as_there = docker.clone().as_in_the_terminal(shell, root);
                as_there.unwrap_or(docker)
            }),
        }
    }

    fn reach(&self, tool: Tool) -> Reach {
        let reached = match tool {
            Tool::GitHub => github(self.github.as_ref()),
            Tool::GitLab => gitlab(self.gitlab.as_ref()),
            Tool::Docker => match &self.docker {
                None => Err(Lack::NoProgram),
                Some(docker) => docker.containers().map(|_| Reach::Runs),
            },
        };
        reached.unwrap_or_else(Reach::Lacks)
    }
}

fn github(program: Option<&Program>) -> Result<Reach, Lack> {
    let program = program.ok_or(Lack::NoProgram)?.clone().unattended();
    let told = program.asked(&["api", "user", "--jq", ".login"], ANSWER_COMES)?;
    Ok(Reach::Connected(told.text().trim().to_owned()))
}

fn gitlab(program: Option<&Program>) -> Result<Reach, Lack> {
    let program = program.ok_or(Lack::NoProgram)?.clone().unattended();
    let told = program.asked(&["api", "user"], ANSWER_COMES)?;
    let told: Value = serde_json::from_str(&told.text()).unwrap_or_default();
    let name = told.get("username").and_then(Value::as_str);
    name.map(|name| Reach::Connected(name.to_owned()))
        .ok_or(Lack::NoSignIn)
}

impl Connections {
    pub fn may_look_around(&mut self) {
        self.finds = Some(Arc::new(Tools::on_this_mac));
    }

    pub fn can_look_around(&self) -> bool {
        self.finds.is_some()
    }

    pub fn use_tools(&mut self, finds: FindsTools) {
        self.finds = Some(finds);
    }

    pub fn chosen(&self) -> Option<ProjectId> {
        self.chosen
    }

    pub fn choose(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.chosen = Some(project);
        cx.notify();
    }

    pub fn checked(&self, project: ProjectId) -> Option<&Checked> {
        self.checked.get(&project)
    }

    pub fn reach(&self, tool: Tool) -> Option<&Reach> {
        self.tools.get(&tool)
    }

    pub fn pretend(&mut self, project: ProjectId, said: &str, cx: &mut Context<Self>) {
        let checked = Checked {
            at: time::now(),
            servers: Ok(Arc::new(McpServers::said(said, &[]))),
            ground: None,
        };
        self.checked.insert(project, checked);
        self.chosen = Some(project);
        self.tools = HashMap::from([
            (Tool::GitHub, Reach::Connected(PERSON.to_owned())),
            (Tool::GitLab, Reach::Lacks(Lack::NoProgram)),
            (Tool::Docker, Reach::Runs),
        ]);
        cx.notify();
    }

    pub fn is_checking(&self, project: ProjectId) -> bool {
        let checking = self.checking.as_ref();
        checking.is_some_and(|(known, _)| *known == project)
    }

    pub fn is_looking(&self) -> bool {
        self.looking.is_some()
    }

    pub fn server(&self, project: ProjectId, known: Known) -> Option<&McpServer> {
        let checked = self.checked(project)?;
        checked.servers.as_ref().ok()?.of_the(known)
    }

    pub fn forgets_the_lacks(&mut self, cx: &mut Context<Self>) {
        let known = self.tools.len();
        self.tools
            .retain(|_, reach| !matches!(reach, Reach::Lacks(_)));
        if self.tools.len() < known {
            cx.notify();
        }
    }

    pub fn check(&mut self, project: ProjectId, around: Around, cx: &mut Context<Self>) {
        self.check_as(project, around, None, cx);
    }

    pub fn check_as(
        &mut self,
        project: ProjectId,
        around: Around,
        person: Option<Person>,
        cx: &mut Context<Self>,
    ) {
        let Some(finds) = self.finds.clone().filter(|_| self.checking.is_none()) else {
            return;
        };
        self.chosen = Some(project);
        self.looks(around.clone(), cx);
        let lists = cx.background_spawn(async move {
            let ground = person.map(|person| Arc::new(Ground::read(&around.root, &person)));
            let program = finds(&around).claude.ok_or(Lack::NoProgram);
            let servers = program.and_then(|program| McpServers::of(&program, &around.root));
            (servers.map(Arc::new), ground)
        });
        let checking = cx.spawn(async move |this, cx| {
            let (servers, ground) = lists.await;
            let _ = this.update(cx, |this, cx| {
                let at = time::now();
                let checked = Checked {
                    at,
                    servers,
                    ground,
                };
                this.checked.insert(project, checked);
                this.checking = None;
                cx.notify();
            });
        });
        self.checking = Some((project, checking));
        cx.notify();
    }

    pub fn looks(&mut self, around: Around, cx: &mut Context<Self>) {
        let Some(finds) = self.finds.clone() else {
            return;
        };
        let looks = cx.background_spawn(async move {
            let tools = finds(&around);
            std::thread::scope(|scope| {
                let asked = Tool::ALL.map(|tool| {
                    let tools = &tools;
                    (tool, scope.spawn(move || tools.reach(tool)))
                });
                let told = asked.into_iter();
                told.filter_map(|(tool, asked)| Some((tool, asked.join().ok()?)))
                    .collect::<HashMap<_, _>>()
            })
        });
        self.looking = Some(cx.spawn(async move |this, cx| {
            let tools = looks.await;
            let _ = this.update(cx, |this, cx| {
                this.tools = tools;
                this.looking = None;
                cx.notify();
            });
        }));
        cx.notify();
    }
}
