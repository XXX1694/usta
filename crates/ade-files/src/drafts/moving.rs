use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::page::{self, DRAFT, Page};
use super::{Drafts, name_of};
use crate::place::name_for_the_shelf;

fn inside(path: &Path, folder: &Path) -> Option<PathBuf> {
    let known = name_for_the_shelf(folder);
    let rest = path
        .strip_prefix(folder)
        .or_else(|_| path.strip_prefix(&known));
    rest.ok().map(Path::to_owned)
}

fn joined(folder: &Path, rest: &Path) -> PathBuf {
    match rest.as_os_str().is_empty() {
        true => folder.to_owned(),
        false => folder.join(rest),
    }
}

impl Drafts {
    fn under(&self, place: &Path) -> Vec<(PathBuf, PathBuf, PathBuf)> {
        let files = page::files(&self.folder, DRAFT).into_iter();
        files
            .filter_map(|file| {
                let path = page::path_of(&file)?;
                let rest = inside(&path, place)?;
                Some((file, path, rest))
            })
            .collect()
    }

    pub fn has_any_under(&self, place: &Path) -> bool {
        let _held = self.hold();
        let differs = |page: Page| *page.text != *page.basis.text;
        let mut under = self.under(place).into_iter();
        under.any(|(file, ..)| Page::read(&file).is_some_and(differs))
    }

    pub fn go_along(&self, from: &Path, to: &Path) -> io::Result<usize> {
        let mut held = self.hold();
        let under = self.under(from);
        for (file, path, rest) in &under {
            let new = joined(to, rest);
            let name = name_of(&name_for_the_shelf(&new));
            let turn = self.next();
            let was = file.file_stem().and_then(|name| name.to_str());
            let was = was.map_or_else(|| name_of(path), str::to_owned);
            if was != name {
                page::carry(&self.folder, (&was, file), (&name, &new))?;
                fs::remove_file(file)?;
            }
            held.latest.insert(was, turn);
            held.latest.insert(name, turn);
        }
        Ok(under.len())
    }
}
