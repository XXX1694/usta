use std::fs::{self, File, OpenOptions};
use std::io::{self, Write as _};
use std::os::fd::{AsRawFd as _, RawFd};
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use crate::disk;

pub const FILE: &str = "usta.log";
pub const LONGEST: u64 = 2 * 1024 * 1024;
pub const FILES: u32 = 5;

pub(super) struct Book {
    file: PathBuf,
    longest: u64,
    open: Option<Open>,
}

struct Open {
    file: File,
    length: u64,
}

impl Book {
    pub(super) fn new(folder: &Path, longest: u64) -> Self {
        Self {
            file: folder.join(FILE),
            longest,
            open: None,
        }
    }

    pub(super) fn write(&mut self, line: &str) -> io::Result<RawFd> {
        let length = u64::try_from(line.len()).unwrap_or(u64::MAX);
        if self.open.as_ref().is_some_and(Open::is_gone) {
            self.open = None;
        }
        if self.opened()?.length.saturating_add(length) > self.longest {
            self.turn_the_page()?;
        }
        let open = self.opened()?;
        let written = open.file.write_all(line.as_bytes());
        open.length = open.length.saturating_add(length);
        let descriptor = open.file.as_raw_fd();
        if written.is_err() {
            self.open = None;
        }
        written.map(|()| descriptor)
    }

    fn opened(&mut self) -> io::Result<&mut Open> {
        let open = match self.open.take() {
            Some(open) => open,
            None => self.open_the_last()?,
        };
        Ok(self.open.insert(open))
    }

    fn open_the_last(&self) -> io::Result<Open> {
        if let Some(folder) = self.file.parent() {
            disk::create_own_folder(folder)?;
        }
        disk::create_own_file(&self.file)?;
        let file = OpenOptions::new().append(true).open(&self.file)?;
        let length = file.metadata()?.len();
        Ok(Open { file, length })
    }

    fn turn_the_page(&mut self) -> io::Result<()> {
        self.open = None;
        for number in (0..FILES - 1).rev() {
            match fs::rename(self.numbered(number), self.numbered(number + 1)) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        Ok(())
    }

    fn numbered(&self, number: u32) -> PathBuf {
        match number {
            0 => self.file.clone(),
            number => self.file.with_extension(format!("{number}.log")),
        }
    }
}

impl Open {
    fn is_gone(&self) -> bool {
        self.file.metadata().is_ok_and(|known| known.nlink() == 0)
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;

    fn pages(folder: &Path) -> Vec<(String, fs::Metadata)> {
        let entries = fs::read_dir(folder).unwrap().map(Result::unwrap);
        let mut pages: Vec<_> = entries
            .map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                (name, entry.metadata().unwrap())
            })
            .collect();
        pages.sort_by(|one, other| one.0.cmp(&other.0));
        pages
    }

    #[test]
    fn the_journal_never_grows_beyond_its_pages() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path().join("Logs/Usta");
        let mut book = Book::new(&folder, 1_000);
        for number in 0..500 {
            book.write(&format!("line {number:03} of the journal\n"))
                .unwrap();
        }
        let pages = pages(&folder);
        let names: Vec<&str> = pages.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            names,
            [
                "usta.1.log",
                "usta.2.log",
                "usta.3.log",
                "usta.4.log",
                "usta.log"
            ]
        );
        for (name, known) in &pages {
            assert!(known.len() <= 1_000, "{name}");
            assert_eq!(known.permissions().mode() & 0o777, 0o600, "{name}");
        }
        let last = fs::read_to_string(folder.join(FILE)).unwrap();
        assert!(last.ends_with("line 499 of the journal\n"));
        let before = fs::read_to_string(folder.join("usta.1.log")).unwrap();
        let first = last.lines().next().unwrap();
        let number = |line: &str| line[5..8].parse::<u32>().unwrap();
        assert_eq!(number(before.lines().last().unwrap()) + 1, number(first));
    }

    #[test]
    fn a_folder_the_person_threw_away_is_made_again() {
        let folder = tempfile::tempdir().unwrap();
        let own = folder.path().join("Usta");
        let mut book = Book::new(&own, LONGEST);
        book.write("before\n").unwrap();
        fs::remove_dir_all(&own).unwrap();
        book.write("after\n").unwrap();
        assert_eq!(fs::read_to_string(own.join(FILE)).unwrap(), "after\n");
        drop(book);
        Book::new(&own, LONGEST).write("the next day\n").unwrap();
        let told = fs::read_to_string(own.join(FILE)).unwrap();
        assert_eq!(told, "after\nthe next day\n");
    }
}
