mod bring;
mod ends;
mod paths;

use std::fs::{self, File};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use ade_core::disk;

use self::bring::Bringing;
use self::ends::{ends_who_lives_in, removes};
use self::paths::{Copy, Paths};
use super::shadow::{CONFIG, RAW, finished, quoted};
use super::stands::Stand;
use super::{Checkpoints, milliseconds};
use crate::error::GitError;
use crate::include::as_a_pattern;
use crate::run::Git;
use crate::seed::room_for_copies;

const LAYOUT: &str = "layout.git";
const LOCK: &str = "lock";
const ALTERNATES: &str = "objects/info/alternates";
const EXCLUDE: &str = "info/exclude";
const LEAST_ROOM: u64 = 3 * 1024 * 1024 * 1024;

#[derive(Debug)]
pub struct Apart {
    place: PathBuf,
    work: PathBuf,
    layout: PathBuf,
    folder: PathBuf,
    project: PathBuf,
    lock: PathBuf,
    skipped: Vec<String>,
    paths: Paths,
    _alive: File,
}

impl Apart {
    pub fn begin(kept: &Checkpoints, within: &Path, home: &Path) -> Result<Self, GitError> {
        disk::own_folder(home)?;
        let home = home.canonicalize()?;
        if disk::free_space(&home).is_some_and(|free| free < LEAST_ROOM) {
            return Err(std::io::Error::from(ErrorKind::StorageFull).into());
        }
        let name = format!("{}-{}", std::process::id(), milliseconds());
        let place = home.join(&name);
        let lock = place.with_extension(LOCK);
        let alive = File::create_new(&lock)?;
        alive.lock()?;
        let work = place.join("work");
        let project = kept.root.canonicalize()?;
        let real = within.canonicalize()?;
        let inside = real.strip_prefix(&project).unwrap_or(Path::new(""));
        let folder = match inside.as_os_str().is_empty() {
            true => work.clone(),
            false => work.join(inside),
        };
        let copy = Copy {
            work: &work,
            folder: &folder,
        };
        let paths = Paths::between(within, &project, &kept.common, &copy);
        let apart = Self {
            folder,
            layout: place.join(LAYOUT),
            project,
            place,
            work,
            lock,
            skipped: Vec::new(),
            paths,
            _alive: alive,
        };
        disk::create_own_folder(&apart.work)?;
        apart.gets_a_layout(kept)?;
        apart.gets_a_repository(kept)?;
        Ok(apart)
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn place(&self) -> &Path {
        &self.place
    }

    pub fn brings(&mut self, now: &Stand, stop: &AtomicBool) -> Result<(), GitError> {
        let mut bringing = Bringing {
            project: &self.project,
            work: &self.work,
            home: self.place.parent().unwrap_or(&self.place),
            room: room_for_copies(&self.project, &self.work),
            stop,
            is_short: false,
            paths: &self.paths,
        };
        let brought = bringing.brings(&now.had)?;
        let exclude = self.layout.join(EXCLUDE);
        let mut exclude = File::options().append(true).open(exclude)?;
        for name in &brought.names {
            writeln!(exclude, "{}", as_a_pattern(name))?;
        }
        self.skipped = brought.skipped;
        Ok(())
    }

    pub fn lays(&self, stand: &Stand) -> Result<(), GitError> {
        if self.layout.join("index").exists() {
            self.lays_with(&["clean", "-fdq"])?;
        }
        self.lays_with(&["read-tree", "--reset", "-u", &stand.tree])?;
        if let Some(head) = &stand.head {
            let own = Git::at(&self.work);
            let _ = own.run(&["update-ref", "--no-deref", "HEAD", head]);
            let _ = own.run(&["read-tree", "--reset", head]);
        }
        fs::create_dir_all(&self.folder)?;
        Ok(())
    }

    pub fn lead_here(&self, text: &str) -> String {
        self.paths.lead_here(text)
    }

    pub fn name(&self) -> String {
        let name = self.place.file_name().unwrap_or_default();
        format!("usta-apart-{}", name.to_string_lossy())
    }

    pub fn skipped(&self) -> &[String] {
        &self.skipped
    }

    pub fn lacks(&self, stand: &Stand) -> Vec<String> {
        let is_gone = |name: &&String| {
            let place = self.work.join(name.trim_end_matches('/'));
            fs::symlink_metadata(place).is_err()
        };
        stand.had.iter().filter(is_gone).cloned().collect()
    }

    pub fn clears_what_was_left(home: &Path) {
        for entry in fs::read_dir(home).into_iter().flatten().flatten() {
            let lock = entry.path();
            if lock.extension().is_none_or(|end| end != LOCK) {
                continue;
            }
            let Ok(file) = File::open(&lock) else {
                continue;
            };
            if file.try_lock().is_ok() {
                clears(&lock.with_extension(""), &lock);
            }
        }
    }

    fn lays_with(&self, arguments: &[&str]) -> Result<Vec<u8>, GitError> {
        let mut command = Git::at(&self.work).prepared(arguments)?;
        command
            .env("GIT_DIR", &self.layout)
            .env("GIT_WORK_TREE", &self.work);
        finished(command, arguments, &[])
    }

    fn gets_a_layout(&self, kept: &Checkpoints) -> Result<(), GitError> {
        let shadow = kept.open()?;
        let (theirs, own) = (shadow.theirs.clone(), shadow.own("objects"));
        let layout = self.layout.to_string_lossy().into_owned();
        self.begins(kept, &["--bare", &layout])?;
        let config = self.layout.join("config");
        let written = fs::read_to_string(&config)?;
        let worktree = format!("[core]\n\tworktree = {}\n", quoted(&self.work));
        fs::write(&config, format!("{written}{CONFIG}{worktree}"))?;
        fs::create_dir_all(self.layout.join("info"))?;
        fs::write(self.layout.join("info/attributes"), RAW)?;
        leans_on(&self.layout, &[&theirs, &own])?;
        excludes_the_same(kept, &self.layout)
    }

    fn gets_a_repository(&self, kept: &Checkpoints) -> Result<(), GitError> {
        let work = self.work.to_string_lossy().into_owned();
        self.begins(kept, &[&work])?;
        let own = self.work.join(".git");
        leans_on(&own, &[&kept.common.join("objects")])?;
        excludes_the_same(kept, &own)?;
        let format = "--format=%(objectname) %(refname)";
        let tags = Git::at(&kept.root).run(&["for-each-ref", format, "refs/tags"])?;
        if !tags.is_empty() {
            fs::write(own.join("packed-refs"), tags)?;
        }
        Ok(())
    }

    fn begins(&self, kept: &Checkpoints, what: &[&str]) -> Result<(), GitError> {
        let main = Git::at(&kept.root);
        let format = main.text(&["rev-parse", "--show-object-format"])?;
        let format = format!("--object-format={format}");
        let init = ["init", "--quiet", "--template=", &format];
        main.run(&[&init[..], what].concat()).map(drop)
    }
}

impl Drop for Apart {
    fn drop(&mut self) {
        clears(&self.place, &self.lock);
    }
}

fn clears(place: &Path, lock: &Path) {
    ends_who_lives_in(place);
    if removes(place) {
        let _ = fs::remove_file(lock);
    }
}

fn leans_on(git_dir: &Path, objects: &[&Path]) -> Result<(), GitError> {
    let lines: String = objects
        .iter()
        .map(|objects| format!("{}\n", objects.display()))
        .collect();
    fs::create_dir_all(git_dir.join("objects/info"))?;
    fs::write(git_dir.join(ALTERNATES), lines)?;
    Ok(())
}

fn excludes_the_same(kept: &Checkpoints, git_dir: &Path) -> Result<(), GitError> {
    let theirs = fs::read(kept.common.join(EXCLUDE)).unwrap_or_default();
    fs::create_dir_all(git_dir.join("info"))?;
    let end: &[u8] = if theirs.is_empty() { b"" } else { b"\n" };
    fs::write(git_dir.join(EXCLUDE), [theirs.as_slice(), end].concat())?;
    Ok(())
}
