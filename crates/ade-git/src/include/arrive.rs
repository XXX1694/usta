use std::collections::{BTreeMap, HashSet};
use std::fs::{self, Metadata, Permissions};
use std::io::{self, ErrorKind};
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Component, Path, PathBuf};

use ade_core::disk;

use super::print::Print;
use super::{LIST, files, ignored_among};
use crate::error::GitError;
use crate::run::Git;

const OWN_FOLDER: u32 = 0o700;
const DRAFT: &str = "file";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    LeadsOut,
    TooBig,
    Changed,
    Stands,
    Shown,
    Refused,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    pub path: String,
    pub bytes: u64,
    pub why: Why,
}

pub(crate) struct Place<'a> {
    pub(crate) project: &'a Path,
    pub(crate) slot: &'a Path,
    pub(crate) drafts: &'a Path,
    pub(crate) room: u64,
}

enum Stand {
    Free,
    Ours,
    Same,
    Changed,
    Strange,
}

pub(crate) fn arrive(place: &Place<'_>, known: &mut BTreeMap<String, Print>) -> Vec<LeftOut> {
    all_arrive(place, known).unwrap_or_else(|_| {
        vec![LeftOut {
            path: LIST.to_owned(),
            bytes: 0,
            why: Why::Refused,
        }]
    })
}

fn all_arrive(
    place: &Place<'_>,
    known: &mut BTreeMap<String, Print>,
) -> Result<Vec<LeftOut>, GitError> {
    let coming = files(place.project)?;
    if coming.is_empty() && known.is_empty() {
        return Ok(Vec::new());
    }
    let named = known.keys().map(Path::new);
    let reached = coming.iter().map(PathBuf::as_path).chain(named);
    let hidden = ignored_among(
        &Git::at(place.slot),
        reached.filter(|path| !is_blocked(place.slot, path)),
    )?;
    let mut arrival = Arrival {
        place,
        known,
        hidden,
        room: place.room,
        left_out: Vec::new(),
    };
    let _ = fs::remove_file(place.drafts.join(DRAFT));
    disk::create_own_folder(place.drafts)?;
    let stays = arrival.takes(&coming);
    arrival.lets_go(&stays);
    let left_out = arrival.left_out;
    let _ = fs::remove_dir(place.drafts);
    Ok(left_out)
}

struct Arrival<'a> {
    place: &'a Place<'a>,
    known: &'a mut BTreeMap<String, Print>,
    hidden: HashSet<PathBuf>,
    room: u64,
    left_out: Vec<LeftOut>,
}

impl Arrival<'_> {
    fn takes(&mut self, coming: &[PathBuf]) -> HashSet<String> {
        let mut stays = HashSet::new();
        for path in coming {
            let source = self.place.project.join(path);
            let Ok(meta) = fs::symlink_metadata(&source) else {
                continue;
            };
            let taken = match (path.to_str(), self.hidden.contains(path)) {
                (None, _) => Err(Why::Refused),
                _ if is_blocked(self.place.slot, path) => Err(Why::Stands),
                (Some(_), false) => match fs::symlink_metadata(self.place.slot.join(path)) {
                    Ok(_) => continue,
                    Err(_) => Err(Why::Shown),
                },
                (Some(name), true) => self.takes_one(name, &source, &meta).map(|()| name),
            };
            match taken {
                Ok(name) => drop(stays.insert(name.to_owned())),
                Err(why) => {
                    leave_no_empty_folder(self.place.slot, path);
                    self.left_out.push(LeftOut {
                        path: path.to_string_lossy().into_owned(),
                        bytes: meta.len(),
                        why,
                    });
                }
            }
        }
        stays
    }

    fn takes_one(&mut self, name: &str, source: &Path, meta: &Metadata) -> Result<(), Why> {
        if meta.is_symlink() && leads_out(self.place.project, source) {
            return Err(Why::LeadsOut);
        }
        let target = self.place.slot.join(name);
        let replaces = match self.stand(name, source, &target)? {
            Stand::Same => return Ok(()),
            Stand::Changed => return Err(Why::Changed),
            Stand::Strange => return Err(Why::Stands),
            Stand::Ours => true,
            Stand::Free => false,
        };
        if meta.len() > self.room {
            return Err(Why::TooBig);
        }
        let print = self.writes(source, meta, &target, replaces)?;
        self.room = self.room.saturating_sub(meta.len());
        self.known.insert(name.to_owned(), print);
        Ok(())
    }

    fn stand(&self, name: &str, source: &Path, target: &Path) -> Result<Stand, Why> {
        self.makes_way(name)?;
        let here = match Print::of(target) {
            Ok(here) => here,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Stand::Free),
            Err(_) => return Err(Why::Stands),
        };
        let there = Print::of(source).map_err(refused)?;
        let known = self.known.get(name);
        Ok(match (here, known) {
            (Some(here), _) if Some(&here) == there.as_ref() => Stand::Same,
            (Some(here), Some(known)) if here != *known => Stand::Changed,
            (Some(_), Some(_)) => Stand::Ours,
            _ => Stand::Strange,
        })
    }

    fn makes_way(&self, name: &str) -> Result<(), Why> {
        let (mut from, mut to) = (
            self.place.project.to_path_buf(),
            self.place.slot.to_path_buf(),
        );
        let above = Path::new(name).parent().into_iter();
        for part in above.flat_map(Path::components) {
            from.push(part);
            to.push(part);
            match fs::symlink_metadata(&to) {
                Ok(found) if found.is_dir() => {}
                Ok(_) => return Err(Why::Stands),
                Err(error) if error.kind() == ErrorKind::NotFound => {
                    let rights = fs::metadata(&from).map_err(refused)?.permissions();
                    let rights = Permissions::from_mode(rights.mode() | OWN_FOLDER);
                    fs::create_dir(&to).map_err(refused)?;
                    fs::set_permissions(&to, rights).map_err(refused)?;
                }
                Err(error) => return Err(refused(error)),
            }
        }
        Ok(())
    }

    fn writes(
        &self,
        source: &Path,
        meta: &Metadata,
        target: &Path,
        replaces: bool,
    ) -> Result<Print, Why> {
        let draft = self.place.drafts.join(DRAFT);
        let written = write(source, meta, &draft).and_then(|()| {
            let print = Print::of(&draft)?.ok_or(ErrorKind::InvalidInput)?;
            match replaces {
                true => fs::rename(&draft, target)?,
                false => put_where_nothing_is(&draft, meta, target)?,
            }
            Ok(print)
        });
        let _ = fs::remove_file(&draft);
        written.map_err(|error: io::Error| match error.kind() {
            ErrorKind::AlreadyExists => Why::Stands,
            _ => Why::Refused,
        })
    }

    fn lets_go(&mut self, stays: &HashSet<String>) {
        let gone: Vec<String> = self
            .known
            .keys()
            .filter(|name| !stays.contains(*name))
            .cloned()
            .collect();
        for name in gone {
            if !self.hidden.contains(Path::new(&name)) {
                self.known.remove(&name);
                continue;
            }
            let target = self.place.slot.join(&name);
            match Print::of(&target) {
                Ok(here) if here.as_ref() == self.known.get(&name) => {
                    if fs::remove_file(&target).is_ok() {
                        self.known.remove(&name);
                        leave_no_empty_folder(self.place.slot, Path::new(&name));
                    }
                }
                Ok(_) => {
                    let is_named = self.left_out.iter().any(|left| left.path == name);
                    if !is_named {
                        self.left_out.push(LeftOut {
                            path: name,
                            bytes: fs::symlink_metadata(&target).map_or(0, |meta| meta.len()),
                            why: Why::Changed,
                        });
                    }
                }
                Err(error) if error.kind() == ErrorKind::NotFound => {
                    self.known.remove(&name);
                }
                Err(_) => {}
            }
        }
    }
}

fn is_blocked(slot: &Path, path: &Path) -> bool {
    let mut above = path.ancestors().skip(1);
    above.any(|folder| fs::symlink_metadata(slot.join(folder)).is_ok_and(|found| !found.is_dir()))
}

fn refused(_: io::Error) -> Why {
    Why::Refused
}

fn write(source: &Path, meta: &Metadata, draft: &Path) -> io::Result<()> {
    if meta.is_symlink() {
        return symlink(fs::read_link(source)?, draft);
    }
    if !meta.is_file() {
        return Err(ErrorKind::InvalidInput.into());
    }
    fs::copy(source, draft)?;
    fs::set_permissions(draft, Permissions::from_mode(meta.permissions().mode()))
}

fn put_where_nothing_is(draft: &Path, meta: &Metadata, target: &Path) -> io::Result<()> {
    match meta.is_symlink() {
        true => symlink(fs::read_link(draft)?, target),
        false => fs::hard_link(draft, target),
    }
}

fn leads_out(project: &Path, link: &Path) -> bool {
    let Ok(leads) = fs::read_link(link) else {
        return true;
    };
    if leads.is_absolute() {
        return true;
    }
    let above = link.parent().unwrap_or(project);
    if let Ok(real) = above.join(&leads).canonicalize() {
        return !real.starts_with(project);
    }
    let mut depth = above
        .strip_prefix(project)
        .map_or(0, |inside| inside.components().count());
    for part in leads.components() {
        match part {
            Component::ParentDir if depth == 0 => return true,
            Component::ParentDir => depth -= 1,
            Component::Normal(_) => depth += 1,
            _ => {}
        }
    }
    false
}

fn leave_no_empty_folder(slot: &Path, file: &Path) {
    let above = file.ancestors().skip(1);
    for folder in above.filter(|folder| !folder.as_os_str().is_empty()) {
        if fs::remove_dir(slot.join(folder)).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::isolate;

    #[test]
    fn without_clones_a_big_file_stays_and_the_small_ones_come() {
        isolate();
        let home = tempfile::tempdir().unwrap();
        let base = home.path().canonicalize().unwrap();
        let (project, slot) = (base.join("project"), base.join("slot"));
        for root in [&project, &slot] {
            fs::create_dir(root).unwrap();
            fs::write(root.join(".gitignore"), "*.key\n").unwrap();
            Git::at(root).run(&["init", "--quiet"]).unwrap();
        }
        fs::write(project.join(LIST), "*.key\n").unwrap();
        for (name, size) in [("a.key", 6), ("b.key", 8), ("c.key", 4)] {
            fs::write(project.join(name), vec![b'k'; size]).unwrap();
        }
        let place = Place {
            project: &project,
            slot: &slot,
            drafts: &base.join("drafts"),
            room: 10,
        };
        let mut known = BTreeMap::new();
        let left_out = arrive(&place, &mut known);
        let big = LeftOut {
            path: "b.key".to_owned(),
            bytes: 8,
            why: Why::TooBig,
        };
        assert_eq!(left_out, [big]);
        assert!(known.keys().eq(["a.key", "c.key"]));
        assert!(!slot.join("b.key").exists());
    }

    #[test]
    fn a_list_nobody_can_read_takes_nothing_away() {
        isolate();
        let home = tempfile::tempdir().unwrap();
        let slot = home.path().join("slot");
        fs::create_dir(&slot).unwrap();
        fs::write(slot.join("a.key"), "key").unwrap();
        fs::create_dir(home.path().join(LIST)).unwrap();
        let print = Print::of(&slot.join("a.key")).unwrap().unwrap();
        let mut known = BTreeMap::from([("a.key".to_owned(), print)]);
        let place = Place {
            project: home.path(),
            slot: &slot,
            drafts: &home.path().join("drafts"),
            room: u64::MAX,
        };
        let left_out = arrive(&place, &mut known);
        assert_eq!(left_out[0].path, LIST);
        assert_eq!((left_out.len(), known.len()), (1, 1));
        assert!(slot.join("a.key").exists());
    }
}
