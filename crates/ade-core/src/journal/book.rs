use std::fs::{self, File, OpenOptions, Permissions, TryLockError};
use std::io::{self, Write as _};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use super::last_words;
use super::tail::TAIL;
use crate::disk;

pub const FILE: &str = "usta.log";
pub const LONGEST: u64 = 2 * 1024 * 1024;
pub const FILES: u32 = 5;
const OWN_FILE: u32 = 0o600;
const EVERY_RIGHT: u32 = 0o777;
const TURNS: u32 = 8;
const LOOKS: u32 = 200;
const A_MOMENT: Duration = Duration::from_millis(1);

pub(super) struct Book {
    file: PathBuf,
    longest: u64,
    open: Option<File>,
    is_torn: bool,
}

impl Book {
    pub(super) fn new(folder: &Path, longest: u64) -> Self {
        Self {
            file: folder.join(FILE),
            longest,
            open: None,
            is_torn: false,
        }
    }

    pub(super) fn write(&mut self, line: &str) -> io::Result<()> {
        let written = self.put_down(line);
        if written.is_err() {
            self.put_away();
        }
        written
    }

    fn put_down(&mut self, line: &str) -> io::Result<()> {
        let length = u64::try_from(line.len()).unwrap_or(u64::MAX);
        for _ in 0..TURNS {
            let page = self.opened()?;
            wait_for(page);
            let filled = page.metadata()?.len();
            if !self.is_still_the_last() {
                self.put_away();
            } else if filled > 0 && filled.saturating_add(length) > self.longest {
                self.turn_the_page()?;
            } else {
                break;
            }
        }
        let apart = if self.is_torn { "\n" } else { "" };
        let whole = format!("{apart}{line}");
        let page = self.opened()?;
        let before = page.metadata()?.len();
        let written = match TAIL.is_closed() {
            true => Ok(()),
            false => page.write_all(whole.as_bytes()),
        };
        let has_a_part = page.metadata().is_ok_and(|after| after.len() > before);
        let let_go = page.unlock();
        self.is_torn = written.is_err() && (self.is_torn || has_a_part);
        written.and(let_go)
    }

    fn put_away(&mut self) {
        last_words::go_nowhere();
        self.open = None;
    }

    fn is_still_the_last(&self) -> bool {
        let here = self.open.as_ref().and_then(|open| open.metadata().ok());
        let known = here.zip(fs::symlink_metadata(&self.file).ok());
        known.is_some_and(|(here, there)| (here.dev(), here.ino()) == (there.dev(), there.ino()))
    }

    fn opened(&mut self) -> io::Result<&mut File> {
        let open = match self.open.take() {
            Some(open) => open,
            None => self.open_the_last()?,
        };
        Ok(self.open.insert(open))
    }

    fn open_the_last(&self) -> io::Result<File> {
        if let Some(folder) = self.file.parent() {
            disk::create_own_folder(folder)?;
            if !folder.is_symlink() {
                disk::close_folder(folder)?;
            }
        }
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .mode(OWN_FILE)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(&self.file)?;
        let known = file.metadata()?;
        if !known.is_file() || known.nlink() != 1 || known.uid() != unsafe { libc::geteuid() } {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        if known.permissions().mode() & EVERY_RIGHT != OWN_FILE {
            file.set_permissions(Permissions::from_mode(OWN_FILE))?;
        }
        last_words::go_to(&file);
        Ok(file)
    }

    fn turn_the_page(&mut self) -> io::Result<()> {
        for number in (0..FILES - 1).rev() {
            match fs::rename(self.numbered(number), self.numbered(number + 1)) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        let next = self.open_the_last()?;
        self.open = Some(next);
        Ok(())
    }

    fn numbered(&self, number: u32) -> PathBuf {
        match number {
            0 => self.file.clone(),
            number => self.file.with_extension(format!("{number}.log")),
        }
    }
}

fn wait_for(page: &File) {
    for _ in 0..LOOKS {
        match page.try_lock() {
            Err(TryLockError::WouldBlock) => thread::sleep(A_MOMENT),
            _ => return,
        }
    }
}

#[cfg(test)]
mod tests {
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

    #[test]
    fn two_who_write_into_one_folder_keep_to_the_same_pages() {
        let folder = tempfile::tempdir().unwrap();
        let write = |who: char| {
            let folder = folder.path().to_owned();
            thread::spawn(move || {
                let mut book = Book::new(&folder, 4_000);
                for number in 0..2_000 {
                    book.write(&format!("{who} line {number:04}\n")).unwrap();
                }
            })
        };
        for writer in [write('a'), write('b')] {
            writer.join().unwrap();
        }
        let pages = pages(folder.path());
        assert_eq!(pages.len(), 5);
        for (name, known) in &pages {
            assert!(known.len() <= 4_000, "{name}: {}", known.len());
        }
    }

    #[test]
    fn a_linked_folder_keeps_the_rights_it_had() {
        let folder = tempfile::tempdir().unwrap();
        let theirs = folder.path().join("theirs");
        fs::create_dir(&theirs).unwrap();
        fs::set_permissions(&theirs, Permissions::from_mode(0o755)).unwrap();
        let own = folder.path().join("Usta");
        std::os::unix::fs::symlink(&theirs, &own).unwrap();
        Book::new(&own, LONGEST).write("a line\n").unwrap();
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(&theirs), mode(&theirs.join(FILE))), (0o755, 0o600));
    }

    #[test]
    fn a_link_in_the_place_of_the_log_is_not_followed() {
        let folder = tempfile::tempdir().unwrap();
        let own = folder.path().join("Usta");
        fs::create_dir(&own).unwrap();
        fs::set_permissions(&own, Permissions::from_mode(0o777)).unwrap();
        let theirs = folder.path().join("diary.txt");
        fs::write(&theirs, "mine").unwrap();
        fs::set_permissions(&theirs, Permissions::from_mode(0o644)).unwrap();
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        for hard in [false, true] {
            match hard {
                true => fs::hard_link(&theirs, own.join(FILE)).unwrap(),
                false => std::os::unix::fs::symlink(&theirs, own.join(FILE)).unwrap(),
            }
            assert!(Book::new(&own, LONGEST).write("a line\n").is_err());
            assert_eq!(fs::read_to_string(&theirs).unwrap(), "mine");
            assert_eq!((mode(&theirs), mode(&own)), (0o644, 0o700));
            fs::remove_file(own.join(FILE)).unwrap();
        }
        Book::new(&own, LONGEST).write("a line\n").unwrap();
    }
}
