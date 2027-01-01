use std::path::PathBuf;

use ade_core::{Scene, journal};
use ade_release::Plan;
use anyhow::{Context as _, Result, bail};

use crate::carried::{self, Board};
use crate::closed;
use crate::cockpit::Person;
use crate::storage;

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
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Launch> {
        Launch::from_args(args.iter().map(|arg| (*arg).to_owned()))
    }

    #[test]
    fn a_window_with_its_own_data_never_reads_the_home_of_the_person() {
        let own = parse(&["--data", "/tmp/usta/test.db"]).unwrap_or_default();
        let person = own.person().map(|person| (person.home, person.config));
        assert_eq!(person, Some((PathBuf::from("/tmp/usta/person"), None)));
        for alone in ["--demo", "--smoke", "--gallery"] {
            let launch = parse(&[alone]).unwrap_or_default();
            assert_eq!(launch.person(), None, "{alone}");
        }
    }

    #[test]
    fn flags_choose_the_feed_and_the_store() {
        let plain = parse(&[]).unwrap_or_default();
        assert!(!plain.demo && !plain.smoke);
        assert_eq!(plain.store_path(), storage::default_path());

        let smoke = parse(&["--smoke"]).unwrap_or_default();
        assert!(smoke.smoke);
        assert_eq!(smoke.store_path(), None);

        let kept = parse(&["--smoke", "--data", "/tmp/usta/test.db"]).unwrap_or_default();
        assert_eq!(kept.store_path(), Some(PathBuf::from("/tmp/usta/test.db")));

        let demo = parse(&["--demo", "--data", "/tmp/usta/test.db"]).unwrap_or_default();
        assert!(demo.demo);
        assert_eq!(demo.store_path(), None);

        let opened = parse(&["/work/harbor_app", "--demo", "."]).unwrap_or_default();
        assert_eq!(
            opened.projects,
            [PathBuf::from("/work/harbor_app"), PathBuf::from(".")]
        );

        assert_eq!(smoke.bridge_home(), None);
        assert_eq!(kept.bridge_home(), None);
        assert_eq!(demo.bridge_home(), None);
        let own = parse(&["--data", "/tmp/usta/test.db"]).unwrap_or_default();
        assert_eq!(own.bridge_home(), Some(PathBuf::from("/tmp/usta")));
        assert_eq!(
            plain.bridge_home(),
            storage::default_path().map(|store| storage::home_of(&store))
        );

        assert_eq!(
            own.worktrees_home(),
            Some(PathBuf::from("/tmp/usta/worktrees"))
        );
        assert_eq!(smoke.worktrees_home(), None);
        assert_eq!(
            own.journal_folder(),
            Some(PathBuf::from("/tmp/usta/usta-logs"))
        );
        assert!(
            plain
                .journal_folder()
                .is_none_or(|folder| folder.ends_with("Library/Logs/Usta"))
        );
        for quiet in [&smoke, &kept, &demo] {
            assert_eq!(quiet.journal_folder(), None);
        }
        assert!(
            plain
                .worktrees_home()
                .is_none_or(|home| home.ends_with(".ade/worktrees"))
        );
        assert_eq!(
            own.prefs_file(),
            Some(PathBuf::from("/tmp/usta/settings.json"))
        );
        assert_eq!(smoke.prefs_file(), None);
        assert_eq!(kept.prefs_file(), None);
        assert_eq!(demo.prefs_file(), None);
        assert!(parse(&["--data"]).is_err());
        assert!(parse(&["--verbose"]).is_err());
    }

    #[test]
    fn a_scene_is_a_demo_and_touches_nothing_of_the_person() {
        let staged = parse(&["--demo", "--scene", "permission-edit"]).unwrap_or_default();
        assert_eq!(staged.scene, Some(Scene::PermissionEdit));
        let alone = parse(&["--scene", "home", "--data", "/tmp/usta/test.db"]).unwrap_or_default();
        assert!(alone.demo);
        assert_eq!(alone.store_path(), None);
        assert_eq!(alone.bridge_home(), None);
        assert_eq!(alone.prefs_file(), None);
        assert_eq!(alone.worktrees_home(), None);
        assert_eq!(alone.journal_folder(), None);
        assert!(parse(&["--scene"]).is_err());
        assert!(parse(&["--scene", "nowhere"]).is_err());
    }

    #[test]
    fn a_new_version_shows_that_it_begins_before_it_is_put_in_place() {
        let begins = parse(&[ade_release::BEGINS]).unwrap_or_default();
        assert!(begins.only_begins);
        assert!(crate::run(begins).is_ok(), "and opens nothing");
    }

    #[test]
    fn the_gallery_reads_and_writes_nothing() {
        let gallery = parse(&["--gallery", "--data", "/tmp/usta/test.db"]).unwrap_or_default();
        assert!(gallery.gallery);
        assert_eq!(gallery.store_path(), None);
        assert_eq!(gallery.bridge_home(), None);
        assert_eq!(gallery.worktrees_home(), None);
        assert_eq!(gallery.journal_folder(), None);
        assert_eq!(gallery.prefs_file(), None);
    }

    #[test]
    fn the_screen_helper_mode_needs_a_simulator_and_a_port() {
        let helping = parse(&["--simulator-screen", "udid", "port"]).unwrap_or_default();
        assert_eq!(
            helping.screen,
            Some(Screening::Simulator {
                udid: "udid".to_owned(),
                port: "port".to_owned(),
            })
        );
        assert_eq!(parse(&[]).unwrap_or_default().screen, None);
        assert!(parse(&["--simulator-screen", "udid"]).is_err());
    }

    #[test]
    fn the_iphone_helper_mode_takes_any_name_of_a_phone() {
        let helping = parse(&["--iphone-screen", "udid", "--my phone"]).unwrap_or_default();
        let udid = "udid".to_owned();
        let name = "--my phone".to_owned();
        assert_eq!(helping.screen, Some(Screening::Iphone { udid, name }));
        assert!(parse(&["--iphone-screen", "udid"]).is_err());
    }

    #[test]
    fn the_pasteboard_door_needs_a_board_a_count_and_a_folder() {
        let asked = parse(&["--read-pasteboard", "drag", "7", "/tmp/usta"]).unwrap_or_default();
        assert_eq!(
            asked.fetch,
            Some(Board {
                name: "drag".to_owned(),
                written: 7,
                folder: PathBuf::from("/tmp/usta"),
            })
        );
        assert!(parse(&["--read-pasteboard", "drag", "7"]).is_err());
        assert!(parse(&["--read-pasteboard", "drag", "new", "/tmp/usta"]).is_err());
    }

    #[test]
    fn the_tool_server_mode_needs_a_home_and_a_session() {
        let proxying =
            parse(&["--mcp", "--home", "/tmp/usta", "--session", "s-1"]).unwrap_or_default();
        assert_eq!(
            proxying.proxy,
            Some(Proxying {
                home: PathBuf::from("/tmp/usta"),
                session: "s-1".to_owned(),
            })
        );
        assert_eq!(parse(&[]).unwrap_or_default().proxy, None);
        assert!(parse(&["--mcp"]).is_err());
        assert!(parse(&["--mcp", "--home", "/tmp/usta"]).is_err());
        assert!(parse(&["--mcp", "--session", "s-1", "--home"]).is_err());
    }
}
