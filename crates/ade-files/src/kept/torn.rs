use std::fs::{self, File};
use std::path::{Path, PathBuf};

use super::writing::{Entry, all_in, is_under_way, lies_apart};
use super::{Kept, Kind, Version};
use crate::open::read;
use crate::save::{Refused, is_a_fresh_name, overwrite, remove};

#[derive(Clone, Debug)]
pub struct Torn {
    pub path: PathBuf,
    pub before: Version,
    entry: PathBuf,
}

impl Kept {
    pub fn after_a_crash(&self) -> Vec<Torn> {
        let left = all_in(&self.folder);
        left.into_iter()
            .filter(|(path, _)| !is_under_way(path))
            .filter_map(|(path, entry)| {
                let torn = entry.and_then(|entry| self.look_at(&path, entry));
                if torn.is_none() {
                    fs::remove_file(&path).ok();
                }
                torn
            })
            .collect()
    }

    fn look_at(&self, path: &Path, entry: Entry) -> Option<Torn> {
        if let Some(fresh) = &entry.fresh
            && (lies_apart(&self.folder, fresh) || is_a_fresh_name(fresh))
        {
            self.gather(&entry, fresh);
        }
        let before = Version::at(entry.copy?)?;
        let now = Some(*read(&entry.path).ok()?.stamp.sum());
        (now != entry.old && now != entry.new).then(|| Torn {
            path: entry.path,
            before,
            entry: path.to_owned(),
        })
    }

    fn gather(&self, entry: &Entry, fresh: &Path) {
        let Ok(found) = read(fresh) else {
            return;
        };
        let was_saved = Some(*found.stamp.sum()) == entry.old;
        let kind = if was_saved { Kind::Saved } else { Kind::Aside };
        let mut of = self.subject(&entry.path, &entry.path);
        of.is_private |= entry.old.is_none();
        self.receive(of, fresh, found.stamp.sum(), kind).ok();
        remove(fresh);
    }

    pub fn put_back(&self, torn: &Torn) -> Result<(), Refused> {
        let half = read(&torn.path)?;
        let whole = fs::read(torn.before.file())?;
        self.keep(&torn.path, &half.bytes)?;
        let file = File::options().write(true).open(&torn.path)?;
        overwrite(&file, &whole)?;
        self.leave(torn);
        Ok(())
    }

    pub fn leave(&self, torn: &Torn) {
        fs::remove_file(&torn.entry).ok();
    }
}
