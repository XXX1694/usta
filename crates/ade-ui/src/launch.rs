use std::path::PathBuf;

use ade_core::{Scene, SessionId, journal};
use ade_release::Plan;
use anyhow::{Context as _, Result, bail};

use crate::carried::{self, Board};
use crate::cockpit::Person;
use crate::menu_bar::{self, Lit};
use crate::{closed, sounds, storage, tools};

const WORKTREES: &str = "worktrees";
const PERSON: &str = "person";
const JOURNAL: &str = "usta-logs";
const UPDATE: &str = "update";
const SOUNDS: &str = "--write-sounds";
const SOUNDS_NEED: &str = "`--write-sounds` needs a folder";
const PLAN_NEEDS: &str = "`--finish-update` needs a plan";
pub const USAGE: &str = "usage: ade-ui [--smoke] [--demo [--scene <name>]] [--gallery] [--data <file>] [project folder]...";
const SCREEN_NEEDS: &str = "`--simulator-screen` needs a simulator and a port";
const IPHONE_NEEDS: &str = "`--iphone-screen` needs an iPhone and its name";
const BOARD_NEEDS: &str = "`--read-pasteboard` needs a name, a count and a folder";
const PROXY_NEEDS: &str = "`--mcp` needs `--home <folder>` and `--session <id>`";
const LAMP_NEEDS: &str = "`--menu-bar` needs `shown` or `unseen`";
const SHOW_NEEDS: &str = "`--show` needs the id of a session";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Launch {
    pub smoke: bool,
    pub demo: bool,
    pub scene: Option<Scene>,
    pub gallery: bool,
    pub data: Option<PathBuf>,
    pub projects: Vec<PathBuf>,
    pub proxy: Option<Proxying>,
    pub screen: Option<Screening>,
    pub fetch: Option<Board>,
    pub finish: Option<Plan>,
    pub only_begins: bool,
    pub sounds: Option<PathBuf>,
    pub lamp: Option<Lit>,
    pub shows: Option<SessionId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screening {
    Simulator { udid: String, port: String },
    Iphone { udid: String, name: String },
}

impl Screening {
    pub fn serves(&self) -> Result<()> {
        match self {
            Screening::Simulator { udid, port } => {
                ade_devices::ios::serve_screen(udid, port).context("showing the simulator's screen")
            }
            Screening::Iphone { udid, name } => ade_devices::phones::serve_screen(udid, name)
                .context("showing the screen of the iPhone"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proxying {
    pub home: PathBuf,
    pub session: String,
}

impl Launch {
    pub fn from_args(args: impl IntoIterator<Item = String>) -> Result<Self> {
        let mut launch = Self::default();
        let mut args = args.into_iter();
        let (mut proxying, mut home, mut session) = (false, None, None);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--smoke" => launch.smoke = true,
                "--demo" => launch.demo = true,
                "--scene" => {
                    launch.scene = Some(scene_of(args.next())?);
                    launch.demo = true;
                }
                "--gallery" => launch.gallery = true,
                "--data" => {
                    let file = args
                        .next()
                        .with_context(|| format!("`--data` needs a file\n{USAGE}"))?;
                    launch.data = Some(PathBuf::from(file));
                }
                ade_devices::ios::SCREEN_FLAG => {
                    let (Some(udid), Some(port)) = (args.next(), args.next()) else {
                        bail!("{SCREEN_NEEDS}\n{USAGE}");
                    };
                    launch.screen = Some(Screening::Simulator { udid, port });
                }
                ade_devices::phones::SCREEN_FLAG => {
                    let (Some(udid), Some(name)) = (args.next(), args.next()) else {
                        bail!("{IPHONE_NEEDS}\n{USAGE}");
                    };
                    launch.screen = Some(Screening::Iphone { udid, name });
                }
                carried::DOOR => {
                    let (Some(name), Some(written), Some(folder)) =
                        (args.next(), args.next(), args.next())
                    else {
                        bail!("{BOARD_NEEDS}\n{USAGE}");
                    };
                    launch.fetch = Some(Board {
                        name,
                        written: written.parse().context(BOARD_NEEDS)?,
                        folder: PathBuf::from(folder),
                    });
                }
                SOUNDS => {
                    let folder = args.next().map(PathBuf::from);
                    launch.sounds = Some(folder.context(SOUNDS_NEED)?);
                }
                ade_release::FLAG => {
                    let plan = args.next().and_then(|words| Plan::read(&words));
                    launch.finish = Some(plan.context(PLAN_NEEDS)?);
                }
                ade_release::BEGINS => launch.only_begins = true,
                ade_host::lamp::FLAG => {
                    let how = args.next().and_then(|how| Lit::named(&how));
                    launch.lamp = Some(how.with_context(|| format!("{LAMP_NEEDS}\n{USAGE}"))?);
                }
                menu_bar::SHOW => {
                    let session = args.next().and_then(|id| id.parse().ok());
                    launch.shows = Some(session.with_context(|| format!("{SHOW_NEEDS}\n{USAGE}"))?);
                }
                ade_mcp::PROXY_FLAG => proxying = true,
                ade_mcp::HOME_FLAG => home = args.next().map(PathBuf::from),
                ade_mcp::SESSION_FLAG => session = args.next(),
                flag if flag.starts_with('-') => bail!("unknown argument `{flag}`\n{USAGE}"),
                folder => launch.projects.push(PathBuf::from(folder)),
            }
        }
        if proxying {
            let (Some(home), Some(session)) = (home, session) else {
                bail!("{PROXY_NEEDS}\n{USAGE}");
            };
            launch.proxy = Some(Proxying { home, session });
        }
        Ok(launch)
    }

    pub fn helps(&self) -> Option<Result<()>> {
        if let Some(proxying) = &self.proxy {
            return Some(tools::serve(proxying));
        }
        if let Some(screening) = &self.screen {
            return Some(screening.serves());
        }
        if let Some(board) = &self.fetch {
            return Some(carried::serve(board).context("reading the pasteboard"));
        }
        if let Some(folder) = &self.sounds {
            return Some(sounds::write_into(folder).context("writing the sounds"));
        }
        self.lamp.map(|lit| menu_bar::serve(lit, self))
    }

    pub fn bridge_home(&self) -> Option<PathBuf> {
        if self.smoke || self.gallery {
            return None;
        }
        self.store_path().map(|store| storage::home_of(&store))
    }

    pub fn person(&self) -> Option<Person> {
        if self.smoke || self.demo || self.gallery {
            return None;
        }
        if let Some(file) = &self.data {
            return Some(Person {
                home: storage::home_of(file).join(PERSON),
                config: None,
            });
        }
        let set = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
        Some(Person {
            home: PathBuf::from(set("HOME")?),
            config: set("CLAUDE_CONFIG_DIR").map(PathBuf::from),
        })
    }

    pub fn worktrees_home(&self) -> Option<PathBuf> {
        if self.smoke || self.demo || self.gallery {
            return None;
        }
        match &self.data {
            Some(file) => Some(storage::home_of(file).join(WORKTREES)),
            None => std::env::var_os("HOME")
                .map(|home| PathBuf::from(home).join(".ade").join(WORKTREES)),
        }
    }

    pub fn prefs_file(&self) -> Option<PathBuf> {
        if self.smoke || self.gallery {
            return None;
        }
        self.store_path()
            .map(|store| storage::home_of(&store).join(ade_core::PREFS_FILE))
    }

    pub fn layout_file(&self) -> Option<PathBuf> {
        self.prefs_file()
            .map(|file| file.with_file_name(ade_core::LAYOUT_FILE))
    }

    pub fn saved_prompts_file(&self) -> Option<PathBuf> {
        self.prefs_file()
            .map(|file| file.with_file_name(ade_core::SAVED_PROMPTS_FILE))
    }

    pub fn update_room(&self) -> Option<PathBuf> {
        if self.demo {
            return None;
        }
        self.bridge_home().map(|home| home.join(UPDATE))
    }

    pub fn journal_folder(&self) -> Option<PathBuf> {
        if self.smoke || self.demo || self.gallery {
            return None;
        }
        match &self.data {
            Some(file) => Some(storage::home_of(file).join(JOURNAL)),
            None => storage::default_journal(),
        }
    }

    pub(crate) fn begins_the_journal(&self) {
        let Some(folder) = self.journal_folder() else {
            return;
        };
        let begun = journal::begin(
            &folder,
            &format!("Usta {} starts", env!("CARGO_PKG_VERSION")),
        );
        if let Err(error) = begun {
            tracing::warn!(%error, "there is no journal");
        }
    }

    pub fn store_path(&self) -> Option<PathBuf> {
        if self.demo || self.gallery {
            return None;
        }
        match &self.data {
            Some(file) => Some(file.clone()),
            None if self.smoke => None,
            None => storage::default_path(),
        }
    }
}

fn scene_of(name: Option<String>) -> Result<Scene> {
    let is_open = |scene: &Scene| !closed::hides_scene(scene.name());
    let open = Scene::ALL.iter().filter(|scene| is_open(scene));
    let known: Vec<&str> = open.map(|scene| scene.name()).collect();
    name.as_deref()
        .and_then(Scene::named)
        .filter(is_open)
        .with_context(|| format!("`--scene` needs one of: {}\n{USAGE}", known.join(", ")))
}

#[cfg(test)]
mod tests;
