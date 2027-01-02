use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::{Arc, Mutex, PoisonError};

use ade_core::{BusEvent, Program, Scene, find_program};
use gpui_kit::{AnyView, App, AppContext as _, Context, Entity, Window};

use crate::cockpit::{Cockpit, GitView};
use crate::shell::Shell;
use crate::tokens::waits;

const FOLDER: &str = "usta-demo-work";
const PROJECT: &str = "harbor_app";
const COPIES: &str = "copies";
const COPY: &str = "2-8";
const KEPT: &str = "kept";
const TOLD: &str = "~/demo/harbor_app";
const TOLD_COPIES: &str = "~/demo/.worktrees/harbor_app";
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
const NOBODY: [&str; 6] = [
    "-c",
    "user.name=Usta",
    "-c",
    "user.email=usta@example.invalid",
    "-c",
    "commit.gpgsign=false",
];

const CONNECTED: [&str; 3] = ["fsck", "--connectivity-only", "--no-dangling"];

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
        let done = git.output(args, waits::GIT_OF_THE_DEMO);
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
        told => {
            let copy = told.strip_prefix(TOLD_COPIES).ok()?;
            Some(folder.join(COPIES).join(copy))
        }
    }
}

impl Table {
    pub(super) fn of(scene: Scene) -> Option<Self> {
        let folder = std::env::temp_dir().join(FOLDER).join(scene.name());
        scene.has_real_files().then_some(Self(folder))
    }

    pub(super) fn holds(&self, events: Vec<BusEvent>) -> Vec<BusEvent> {
        let on_it = |event: BusEvent| match event {
            BusEvent::Project(mut told) => {
                if let Some(root) = moved(&told.root, &self.0) {
                    Arc::make_mut(&mut told).root = root;
                }
                BusEvent::Project(told)
            }
            BusEvent::Session(mut told) => {
                if let Some(root) = moved(&told.project_root, &self.0) {
                    Arc::make_mut(&mut told).project_root = root;
                }
                BusEvent::Session(told)
            }
            other => other,
        };
        events.into_iter().map(on_it).collect()
    }

    fn lays(&self, scene: Scene) -> io::Result<()> {
        let _alone = LAYS.lock().unwrap_or_else(PoisonError::into_inner);
        if self.is_whole(scene) {
            return Ok(());
        }
        let aside = Self(self.0.with_extension(process::id().to_string()));
        aside.is_cleared()?;
        let laid = aside.laid_whole(scene).and_then(|()| {
            fs::create_dir_all(&self.0)?;
            [COPIES, PROJECT].into_iter().try_for_each(|part| {
                let place = Self(self.0.join(part));
                place.is_cleared()?;
                fs::rename(aside.0.join(part), &place.0)
            })
        });
        aside.is_cleared()?;
        laid
    }

    fn is_whole(&self, scene: Scene) -> bool {
        let folder = self.0.join(PROJECT);
        let is_there = |file: &Path| file.exists();
        let copied = self.0.join(COPIES).join(COPY).join(PICKER);
        let parts = matches!(scene, Scene::Parted | Scene::PartedHere);
        let halfway = folder.join(".git/MERGE_HEAD");
        let files = [folder.join(".git/index"), folder.join(PICKER), copied];
        let hand = find_program("git", &[]).map(|git| Hand { git, folder });
        files.iter().all(|file| is_there(file))
            && (!parts || is_there(&halfway))
            && hand.is_some_and(|hand| hand.does(&CONNECTED).is_ok())
    }

    fn is_cleared(&self) -> io::Result<()> {
        match fs::remove_dir_all(&self.0) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn laid_whole(&self, scene: Scene) -> io::Result<()> {
        let folder = self.0.join(PROJECT);
        fs::create_dir_all(&folder)?;
        let git = find_program("git", &[]).ok_or(io::ErrorKind::NotFound)?;
        let hand = Hand { git, folder };
        hand.does(&["init", "--quiet", "--initial-branch=main"])?;
        hand.does(&["config", "user.name", "Usta"])?;
        hand.does(&["config", "user.email", "usta@example.invalid"])?;
        for (name, text) in OTHERS {
            hand.writes(name, text)?;
        }
        hand.commits(BEFORE, "The currency picker")?;
        writes(&self.0.join(COPIES).join(COPY), PICKER, MINE)?;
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

    pub(super) fn comes_to(self, scene: Scene, shell: &Entity<Shell>, cx: &mut App) {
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
            if self.lays(scene).is_err() {
                tracing::warn!("the folder of the demo could not be laid");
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_that_macos_has_thinned_out_is_laid_anew() {
        let room = std::env::temp_dir().join(format!("usta-table-{}", process::id()));
        let table = Table(room.join(Scene::Parted.name()));
        table.lays(Scene::Parted).unwrap();
        assert!(table.is_whole(Scene::Parted));
        let folder = table.0.join(PROJECT);
        fs::remove_dir_all(folder.join(".git/objects")).unwrap();
        assert!(!table.is_whole(Scene::Parted), "a .git alone is no project");
        table.lays(Scene::Parted).unwrap();
        assert!(table.is_whole(Scene::Parted));
        fs::remove_dir_all(room).unwrap();
    }
}
