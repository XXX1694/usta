use std::fs::{self, File};
use std::path::{Path, PathBuf};

use super::writing::{Entry, all_in, erase, is_under_way, left_without_an_entry, lies_apart};
use super::{Kept, Kind, is_a_key};
use crate::apart;
use crate::error::FileError;
use crate::open::{Found, open, read};
use crate::save::{Refused, is_a_fresh_name, overwrite, remove};

#[derive(Clone, Debug)]
pub struct Torn {
    pub path: PathBuf,
    copy: PathBuf,
    is_private: bool,
    entry: PathBuf,
}

impl Torn {
    pub fn before(&self) -> Result<Found, FileError> {
        open(&self.copy)
    }
}

impl Kept {
    pub fn after_a_crash(&self) -> Vec<Torn> {
        let left = all_in(&self.folder);
        let torn = left
            .into_iter()
            .filter(|(path, _)| !is_under_way(path))
            .filter_map(|(path, entry)| {
                let Some(entry) = entry else {
                    erase(&path, None);
                    return None;
                };
                self.look_at(&path, entry)
            })
            .collect();
        for (file, key) in left_without_an_entry(&self.folder) {
            if !is_under_way(&file) {
                self.gather_nameless(&file, &key);
            }
        }
        torn
    }

    fn look_at(&self, path: &Path, entry: Entry) -> Option<Torn> {
        if let Some(fresh) = &entry.fresh
            && (lies_apart(&self.folder, fresh) || is_a_fresh_name(fresh))
        {
            self.gather(&entry, fresh);
        }
        let now = read(&entry.path).ok().map(|now| *now.stamp.sum());
        let is_whole = now.is_none() || now == entry.old || now == Some(entry.new);
        match entry.copy {
            Some(copy) if !is_whole => Some(Torn {
                path: entry.path,
                copy,
                is_private: entry.is_private,
                entry: path.to_owned(),
            }),
            copy => {
                erase(path, copy.as_deref().filter(|_| entry.is_private));
                None
            }
        }
    }

    fn gather_nameless(&self, file: &Path, key: &str) {
        if is_a_key(key)
            && let Ok(found) = read(file)
        {
            let folder = self.folder.join(key);
            apart::folder(&folder).ok();
            self.shelve(&folder, file, found.stamp.sum(), Kind::Aside)
                .ok();
        }
        remove(file);
    }

    fn gather(&self, entry: &Entry, fresh: &Path) {
        let Ok(found) = read(fresh) else {
            return;
        };
        let was_saved = Some(*found.stamp.sum()) == entry.old;
        let kind = if was_saved { Kind::Saved } else { Kind::Aside };
        let mut of = self.subject(&entry.path, &entry.path);
        of.is_private |= entry.is_private;
        self.receive(of, fresh, found.stamp.sum(), kind).ok();
        remove(fresh);
    }

    pub fn put_back(&self, torn: &Torn) -> Result<(), Refused> {
        let half = read(&torn.path)?;
        let whole = fs::read(&torn.copy)?;
        self.keep(&torn.path, &half.bytes)?;
        let file = File::options().write(true).open(&torn.path)?;
        overwrite(&file, &whole)?;
        self.leave(torn);
        Ok(())
    }

    pub fn leave(&self, torn: &Torn) {
        let secret = torn.is_private.then_some(torn.copy.as_path());
        erase(&torn.entry, secret);
    }
}
