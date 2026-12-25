use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::version::Kind;
use super::{Kept, Subject, Version};
use crate::stamp::Sum;

pub(crate) struct Mine {
    folder: PathBuf,
    file: Option<PathBuf>,
    sum: Sum,
}

impl Kept {
    pub(crate) fn mine(&self, of: Subject<'_>, bytes: &[u8], sum: &Sum) -> Mine {
        let written = (!of.is_private).then(|| self.write(of.path, bytes, Kind::Mine));
        Mine {
            folder: self.folder_of(of.path),
            file: written.and_then(Result::ok),
            sum: *sum,
        }
    }
}

impl Mine {
    pub(crate) fn makes_room(&mut self) -> bool {
        let file = self.file.take();
        file.is_some_and(|file| fs::remove_file(file).is_ok())
    }

    pub(crate) fn stands(mut self, before: Option<&Sum>) {
        let Some(file) = self.file.take() else {
            return;
        };
        let all = Version::all_in(&self.folder);
        let is_mine = |version: &&Version| version.kind == Kind::Mine && *version.file() != file;
        for older in all.iter().filter(is_mine) {
            let came_out = |version: &&Version| {
                version.kind == Kind::Saved && before.is_some_and(|sum| version.has_the_sum(sum))
            };
            let is_superseded = before.is_some_and(|sum| older.has_the_sum(sum))
                && all.iter().any(|version| came_out(&version));
            if is_superseded || older.has_the_sum(&self.sum) {
                fs::remove_file(older.file()).ok();
            } else {
                put_aside(older.file()).ok();
            }
        }
        fs::rename(
            &file,
            Version::free_name(&self.folder, &self.sum, Kind::Mine),
        )
        .ok();
    }
}

impl Drop for Mine {
    fn drop(&mut self) {
        if let Some(file) = self.file.take() {
            fs::remove_file(file).ok();
        }
    }
}

fn put_aside(file: &Path) -> io::Result<()> {
    fs::rename(file, file.with_extension(Kind::Aside.name()))
}
