use std::path::PathBuf;
use std::sync::Arc;

use ade_bridge::{LoadedRules, first_request};
use ade_core::{AgentKind, ProjectId, SessionId, TaskSession};
use ade_git::{files_of, ignored_among};
use ade_host::launch::told_to_the_lead;
use ade_project::knowledge::{
    Clash, Ground, Knowledge, Memory, Places, SaidByUsta, Shares, clashes, forget, keep_quiet,
    kept_quiet, knowledge, memory,
};
use chrono::{DateTime, Utc};
use gpui_kit::{AppContext as _, Context, Task};

use super::Cockpit;
use super::agent::SCRIPT_NAME;
use crate::demo_ground::DemoGround;
use crate::prefs;
use crate::trash::Trash;

const LEAD: &str = "lead";
const TOOLS: &str = "usta";
const NOBODY: &str = "nobody";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub home: PathBuf,
    pub config: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub struct Looked {
    pub places: Places,
    pub known: Knowledge,
    pub clashes: Vec<Clash>,
    pub memory: Memory,
    pub shares: Option<Shares>,
    pub last_session: Option<DateTime<Utc>>,
}

struct Last {
    id: SessionId,
    is_in_the_project: bool,
    transcript: Option<PathBuf>,
    begun: DateTime<Utc>,
}

struct Asked {
    project: ProjectId,
    root: PathBuf,
    home: Option<PathBuf>,
    person: Person,
    lead: Option<&'static str>,
    last: Option<Last>,
    demo: Option<DemoGround>,
}

impl Asked {
    fn in_the_demo(mut self) -> Self {
        let Some(ground) = self.demo.take() else {
            return self;
        };
        if let Err(error) = ground.lay() {
            tracing::warn!(%error, "the files of the demo could not be written");
        }
        self.person = Person {
            home: ground.person,
            config: None,
        };
        self.last = Some(Last {
            id: SessionId::new(),
            is_in_the_project: false,
            transcript: Some(ground.talk),
            begun: ade_core::time::now(),
        });
        self.root = ground.root;
        self
    }

    fn look(self) -> Looked {
        let config = self.person.config.as_deref();
        let places = Places::around(&self.root, &self.person.home, config);
        let tree = files_of(&places.root).unwrap_or_default();
        let texts: Vec<(&str, &str)> = self.lead.map(|text| (LEAD, text)).into_iter().collect();
        let usta = SaidByUsta {
            texts: &texts,
            hook_mark: SCRIPT_NAME,
            servers: &[TOOLS],
        };
        let mut known = knowledge(&places, &tree, &usta);
        let last = self.last.as_ref();
        if let (Some(home), Some(last)) = (&self.home, last.filter(|last| last.is_in_the_project)) {
            let seen = LoadedRules::at(home).of(last.id);
            known = known.settled(&places, &seen);
        }
        let ignored = |paths: &[String]| ignored_among(&places.root, paths).unwrap_or_default();
        let ground = Ground {
            places: &places,
            tree: &tree,
            ignored: &ignored,
        };
        let quiet = self
            .home
            .as_deref()
            .map(|home| kept_quiet(home, &self.project.to_string()))
            .unwrap_or_default();
        let mut found = clashes(&known, &ground);
        found.retain(|clash| !quiet.contains(&clash.mark()));
        let whole = last
            .and_then(|last| last.transcript.as_deref())
            .and_then(first_request);
        Looked {
            clashes: found,
            memory: memory(&places),
            shares: whole.map(|whole| known.shares(Some(whole))),
            last_session: whole.and(last).map(|last| last.begun),
            known,
            places,
        }
    }
}

impl Cockpit {
    pub fn data_home(&self) -> Option<PathBuf> {
        self.home()
    }

    pub fn last_session_in(&self, project: ProjectId) -> Option<SessionId> {
        let root = &self.state.project(project)?.root;
        self.last_session_of(project, root).map(|last| last.id)
    }

    fn last_session_of(&self, project: ProjectId, root: &PathBuf) -> Option<Last> {
        let is_known = |session: &&Arc<TaskSession>| {
            session.agent == AgentKind::Claude && session.transcript.is_some()
        };
        let last = self
            .state
            .sessions_in(project)
            .filter(is_known)
            .max_by_key(|session| session.created_at)?;
        Some(Last {
            id: last.id,
            is_in_the_project: last.project_root == *root,
            transcript: last.transcript.clone(),
            begun: last.created_at,
        })
    }

    pub fn look_at_knowledge(
        &self,
        project: ProjectId,
        cx: &mut Context<Self>,
    ) -> Option<Task<Looked>> {
        let root = self.state.project(project)?.root.clone();
        let home = self.home();
        let nobody = || Person {
            home: root.join(".ade").join(NOBODY),
            config: None,
        };
        let prefs = prefs::read(cx);
        let asked = Asked {
            project,
            home,
            person: self.person.clone().unwrap_or_else(nobody),
            lead: prefs
                .orchestrator
                .then(|| told_to_the_lead(prefs.team_by_size)),
            last: self.last_session_of(project, &root),
            root,
            demo: self.demo_ground.clone(),
        };
        Some(cx.background_spawn(async move { asked.in_the_demo().look() }))
    }

    pub fn keep_clash_quiet(
        &self,
        project: ProjectId,
        mark: String,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let home = self.home();
        cx.background_spawn(async move {
            let Some(home) = home else {
                return;
            };
            if let Err(error) = keep_quiet(&home, &project.to_string(), &mark) {
                tracing::warn!(%error, "a hidden remark could not be kept");
            }
        })
    }

    pub fn forget_note(
        &self,
        folder: PathBuf,
        file: PathBuf,
        cx: &mut Context<Self>,
    ) -> Task<Result<(), String>> {
        let trash = Trash::of(cx);
        cx.background_spawn(async move {
            forget(&folder, &file, |file| trash.take(file)).map_err(|error| error.to_string())
        })
    }
}
