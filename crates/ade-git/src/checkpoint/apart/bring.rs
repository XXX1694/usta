use std::fs::{self, File, Metadata};
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use super::paths::Paths;
use crate::error::GitError;
use crate::include::leads_out;
use crate::run::Git;

const WORKTREE: &str = "worktree ";

pub(super) struct Bringing<'a> {
    pub(super) project: &'a Path,
    pub(super) work: &'a Path,
    pub(super) home: &'a Path,
    pub(super) room: u64,
    pub(super) stop: &'a AtomicBool,
    pub(super) is_short: bool,
    pub(super) paths: &'a Paths,
}

#[derive(Default)]
pub(super) struct Brought {
    pub(super) names: Vec<String>,
    pub(super) skipped: Vec<String>,
}

impl Bringing<'_> {
    pub(super) fn brings(&mut self, names: &[String]) -> Result<Brought, GitError> {
        let others = self.others()?;
        let mut brought = Brought::default();
        for name in names {
            if self.stop.load(Ordering::Relaxed) {
                break;
            }
            let plain = name.trim_end_matches('/');
            let (from, to) = (self.project.join(plain), self.work.join(plain));
            let holds_another = others.iter().any(|other| other.starts_with(&from));
            if holds_another || fs::symlink_metadata(&to).is_ok() {
                continue;
            }
            let Ok(about) = fs::symlink_metadata(&from) else {
                continue;
            };
            let leads_away = about.is_symlink() && leads_out(self.project, &from);
            if leads_away && self.leads_within(&from).is_none() {
                continue;
            }
            if let Some(above) = to.parent() {
                fs::create_dir_all(above)?;
            }
            self.is_short = false;
            if self.copies(&from, &to, &about).is_ok() {
                if about.is_file() {
                    self.is_short |= self.paths.change(&to).is_err();
                }
                brought.names.push(name.clone());
            } else {
                self.is_short = true;
            }
            if self.is_short {
                brought.skipped.push(name.clone());
            }
        }
        Ok(brought)
    }

    fn others(&self) -> Result<Vec<PathBuf>, GitError> {
        let listed = Git::at(self.project).text(&["worktree", "list", "--porcelain"])?;
        let places = listed
            .lines()
            .filter_map(|line| line.strip_prefix(WORKTREE));
        let mut places: Vec<PathBuf> = places.map(PathBuf::from).collect();
        places.retain(|place| place != self.project);
        places.push(self.home.to_path_buf());
        Ok(places)
    }

    fn copies(&mut self, from: &Path, to: &Path, about: &Metadata) -> io::Result<()> {
        if self.stop.load(Ordering::Relaxed) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        if about.is_symlink() {
            let leads = self
                .leads_within(from)
                .map_or_else(|| fs::read_link(from), Ok);
            return symlink(leads?, to);
        }
        if about.is_dir() {
            return self.copies_all_in(from, to, about);
        }
        if !about.is_file() {
            return Ok(());
        }
        if about.len() > self.room {
            self.is_short = true;
            return Ok(());
        }
        self.room -= about.len();
        fs::copy(from, to)?;
        if let (Ok(made), Ok(at)) = (File::open(to), about.modified()) {
            let _ = made.set_modified(at);
        }
        Ok(())
    }

    fn leads_within(&self, link: &Path) -> Option<PathBuf> {
        let leads = fs::read_link(link).ok()?;
        let inside = leads.strip_prefix(self.project).ok()?;
        Some(self.work.join(inside))
    }

    fn copies_all_in(&mut self, from: &Path, to: &Path, about: &Metadata) -> io::Result<()> {
        fs::create_dir(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            let (from, to) = (entry.path(), to.join(entry.file_name()));
            let Ok(about) = entry.metadata() else {
                continue;
            };
            let copied = self.copies(&from, &to, &about);
            if copied.is_err() && self.stop.load(Ordering::Relaxed) {
                return copied;
            }
            self.is_short |= copied.is_err();
        }
        self.paths.change_a_python(to);
        fs::set_permissions(to, about.permissions())
    }
}
