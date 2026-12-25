mod ask;
mod choice;
mod consent;
mod form;
mod leads;
mod mending;
mod menu;
mod naming;
mod offering;
mod put;
mod remedies;
mod rename;
pub mod snippet;
mod speaks;
mod ways;

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::Program;
use ade_lsp::{Event, Key, PATIENCE, Servers, Standing, Tongue, Ways, root};
use gpui_kit::Task;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

pub(super) use self::ask::Asker;
pub use self::consent::Consent;
pub use self::mending::Mending;
pub(super) use self::mending::remedies;
pub(super) use self::menu::menu;
pub(super) use self::naming::naming;
pub use self::offering::Offering;
pub use self::rename::Renaming;
use super::reasons::Reason;

const MOST_ALIVE: usize = 6;

pub type Finds = Arc<dyn Fn(&'static str) -> Option<Program> + Send + Sync>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Home {
    pub(super) key: Key,
    pub(super) within: PathBuf,
    pub(super) project: PathBuf,
    pub(super) program: &'static str,
}

#[derive(Default)]
pub struct Tongues {
    servers: Option<Arc<Servers>>,
    finds: Option<Finds>,
    pub(super) consent: Consent,
    pub(super) formed: BTreeSet<String>,
    pub(super) homes: HashMap<PathBuf, Option<Home>>,
    standings: HashMap<Key, Standing>,
    pub(super) hears: Option<Task<()>>,
    awaits_edits: Option<Arc<rename::Known>>,
    asked_of: Option<Arc<rename::Known>>,
    worked_in: Option<BTreeSet<PathBuf>>,
}

pub(super) fn home_of(path: &Path, within: &Path, project: &Path) -> Option<Home> {
    let tongue = Tongue::of_path(path)?;
    let root = root::of(path, tongue, within)?;
    Some(Home {
        program: tongue.recipe(&root).program,
        key: Key { root, tongue },
        within: within.to_owned(),
        project: project.to_owned(),
    })
}

impl Tongues {
    pub(super) fn begins(&mut self) -> Option<UnboundedReceiver<Event>> {
        if self.servers.is_some() {
            return None;
        }
        let finds = self.finds.clone().unwrap_or_else(ways::through_the_shell);
        let (tells, told) = unbounded_channel();
        let ways = Ways {
            finds: Box::new(move |_, recipe| finds(recipe.program)),
            at_most: MOST_ALIVE,
            patience: PATIENCE,
        };
        let servers = Servers::new(ways, move |event| {
            tells.send(event).ok();
        });
        self.servers = Some(Arc::new(servers));
        Some(told)
    }

    pub(super) fn agents_work_in(&mut self, folders: BTreeSet<PathBuf>) {
        let is_known = self.worked_in.as_ref() == Some(&folders);
        if let Some(servers) = self.servers.as_ref().filter(|_| !is_known) {
            servers.agents_work_in(folders.clone());
            self.worked_in = Some(folders);
        }
    }

    pub fn finds_by(&mut self, finds: Finds) {
        self.finds = Some(finds);
    }

    pub(super) fn servers(&self) -> Option<&Arc<Servers>> {
        self.servers.as_ref()
    }

    pub(super) fn home(&self, path: &Path) -> Option<&Home> {
        self.homes.get(path)?.as_ref()
    }

    pub(super) fn stands(&mut self, key: Key, standing: Standing) {
        self.standings.insert(key, standing);
    }

    pub fn program_of(&self, path: &Path) -> Option<&'static str> {
        Some(self.home(path)?.program)
    }

    pub fn standing(&self, path: &Path) -> Option<&Standing> {
        self.standings.get(&self.home(path)?.key)
    }

    pub(super) fn is_reading(&self, path: &Path) -> bool {
        let standing = self.standing(path);
        matches!(standing, Some(Standing::Starting | Standing::Reading))
    }

    pub(super) fn missing(&self) -> Vec<Key> {
        let missing = self.standings.iter();
        let missing = missing.filter(|(_, standing)| matches!(standing, Standing::Missing { .. }));
        missing.map(|(key, _)| key.clone()).collect()
    }

    pub(super) fn last_words(&self, path: &Path) -> Option<String> {
        match self.standing(path)? {
            Standing::Fallen { said, .. } => Some(said.join("\n")),
            _ => None,
        }
    }

    pub(super) fn reason(&self, path: &Path, may_serve: bool) -> Option<Reason> {
        let home = self.home(path)?;
        if !may_serve {
            let is_refused = self.consent.is_refused(&home.project);
            return (!is_refused).then_some(Reason::MayServe(home.program));
        }
        match self.standing(path)? {
            Standing::Missing { program, install } if !self.consent.is_quiet(home) => {
                Some(Reason::NoServer { program, install })
            }
            Standing::Fallen {
                starts_again: false,
                ..
            } => Some(Reason::ServerFell(home.program)),
            Standing::Silent => Some(Reason::ServerSilent(home.program)),
            _ => None,
        }
    }
}
