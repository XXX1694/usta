use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ade_core::{BusEvent, Program, Scene, find_program};
use gpui_kit::{AnyView, App, AppContext as _, Context, Entity, Window};

use crate::cockpit::{Cockpit, GitView};
use crate::shell::Shell;

const FOLDER: &str = "usta-demo-work";
const PROJECT: &str = "harbor";
const COPY: &str = "harbor-2";
const KEPT: &str = "kept";
const TOLD: &str = "~/demo/harbor";
const TOLD_COPIES: &str = "~/demo/.worktrees/harbor";
const PICKER: &str = "lib/expenses/currency_picker.dart";
const BEFORE: &str = include_str!("table/before.dart");
const MINE: &str = include_str!("table/mine.dart");
const THEIRS: &str = include_str!("table/theirs.dart");
const OTHERS: [(&str, &str); 3] = [
    ("README.md", "# Harbor\n\nShared expenses of a trip.\n"),
    ("pubspec.yaml", "name: harbor\n"),
    ("lib/main.dart", "void main() => runApp(const Harbor());\n"),
];
const ADDRESS: &str = "https://github.com/harbor-demo/harbor.git";
const ON_THE_SERVER: &str = "refs/remotes/origin/main";
const BRANCH: &str = "feature/flags";
const PATIENCE: Duration = Duration::from_secs(10);
const NOBODY: [&str; 6] = [
    "-c",
    "user.name=Usta",
    "-c",
    "user.email=usta@example.invalid",
    "-c",
    "commit.gpgsign=false",
];

static LAYS: Mutex<()> = Mutex::new(());

#[derive(Clone)]
pub(super) struct Table(PathBuf);

struct Hand {
    git: PathBuf,
    folder: PathBuf,
}

impl Hand {
    fn does(&self, args: &[&str]) -> io::Result<()> {
        let git = Program::at(&self.git).with(&NOBODY);
        let git = git.in_folder(&self.folder).unattended();
        let done = git.output(args, PATIENCE);
        done.map(drop).map_err(io::Error::other)
    }

    fn writes(&self, name: &str, text: &str) -> io::Result<()> {
        writes(&self.folder, name, text)
    }

    fn commits(&self, picker: &str, message: &str) -> io::Result<()> {
        self.writes(PICKER, picker)?;
        self.does(&["add", "--all"])?;
        self.does(&["commit", "--quiet", "--message", message])
    }
}

fn writes(folder: &Path, name: &str, text: &str) -> io::Result<()> {
    let file = folder.join(name);
    fs::create_dir_all(file.parent().unwrap_or(folder))?;
    fs::write(file, text)
}

fn moved(told: &Path, folder: &Path) -> Option<PathBuf> {
    match told {
        told if told == Path::new(TOLD) => Some(folder.join(PROJECT)),
        told if told.starts_with(TOLD_COPIES) => Some(folder.join(COPY)),
        _ => None,
    }
}

impl Table {
    pub(super) fn of(scene: Scene) -> Option<Self> {
        let folder = std::env::temp_dir().join(FOLDER);
        scene.has_real_files().then_some(Self(folder))
    }

    pub(super) fn holds(&self, events: Vec<BusEvent>) -> Vec<BusEvent> {
        let on_it = |event: BusEvent| match event {
            BusEvent::Project(told) => match moved(&told.root, &self.0) {
                Some(root) => BusEvent::Project(Arc::new(ade_core::Project {
                    root,
                    ..told.as_ref().clone()
                })),
                None => BusEvent::Project(told),
            },
            BusEvent::Session(told) => match moved(&told.project_root, &self.0) {
                Some(project_root) => BusEvent::Session(Arc::new(ade_core::TaskSession {
                    project_root,
                    ..told.as_ref().clone()
                })),
                None => BusEvent::Session(told),
            },
            other => other,
        };
        events.into_iter().map(on_it).collect()
    }

    fn lays(&self, scene: Scene) -> io::Result<()> {
        let _alone = LAYS.lock().unwrap_or_else(PoisonError::into_inner);
        let folder = self.0.join(PROJECT);
        if folder.join(".git").exists() {
            return Ok(());
        }
        fs::create_dir_all(&folder)?;
        let git = find_program("git", &[]).ok_or(io::ErrorKind::NotFound)?;
        let hand = Hand { git, folder };
        hand.does(&["init", "--quiet", "--initial-branch=main"])?;
        for (name, text) in OTHERS {
            hand.writes(name, text)?;
        }
        hand.commits(BEFORE, "The currency picker")?;
        writes(&self.0.join(COPY), PICKER, MINE)?;
        match scene {
            Scene::Parted => self.parts(&hand, "origin/main"),
            Scene::PartedHere => self.parts(&hand, BRANCH),
            _ => hand.writes(PICKER, MINE),
        }
    }

    fn parts(&self, hand: &Hand, other: &str) -> io::Result<()> {
        hand.does(&["switch", "--quiet", "--create", BRANCH])?;
        hand.commits(THEIRS, "Flags beside the currencies")?;
        hand.does(&["update-ref", ON_THE_SERVER, "HEAD"])?;
        hand.does(&["remote", "add", "origin", ADDRESS])?;
        hand.does(&["switch", "--quiet", "main"])?;
        hand.commits(MINE, "The picker remembers the last currency")?;
        let merged = ade_git::merge_here(&hand.folder, other);
        merged.map(drop).map_err(io::Error::other)
    }

    pub(super) fn is_laid(self, scene: Scene, shell: &Entity<Shell>, cx: &mut App) {
        let (cockpit, code) = {
            let shell = shell.read(cx);
            (shell.cockpit().clone(), shell.code().clone())
        };
        let kept = self.0.join(KEPT);
        cx.defer(move |cx| {
            let keeps = |_: AnyView, window: &mut Window, cx: &mut App| {
                code.update(cx, |code, cx| code.keeps_at(&kept, window, cx));
            };
            if let Some(window) = cx.windows().into_iter().next() {
                window.update(cx, keeps).ok();
            }
        });
        let folder = self.0.join(PROJECT);
        let laid = cx.background_spawn(async move {
            if let Err(error) = self.lays(scene) {
                tracing::warn!(%error, "the folder of the demo could not be laid");
            }
            GitView::read(&folder).map(|view| (folder, view))
        });
        cx.spawn(async move |cx| {
            let Ok((folder, view)) = laid.await else {
                return;
            };
            let shows = |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
                cockpit.show_git(folder, view, cx);
            };
            cockpit.update(cx, shows);
        })
        .detach();
    }
}
