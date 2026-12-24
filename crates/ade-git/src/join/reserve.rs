use std::fs::{self, DirBuilder};
use std::io::ErrorKind;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};

use super::back::outside_of_a_sparse_checkout;
use crate::error::GitError;
use crate::foresight::changed;
use crate::run::Git;

const NOBODY_WRITES_THERE: u32 = 0o500;

pub(super) struct Reserved {
    names: Vec<PathBuf>,
    folders: Vec<PathBuf>,
}

impl Reserved {
    pub(super) fn for_what_comes(root: &Path, comes: &str) -> Result<Self, GitError> {
        let git = Git::at(root);
        let new = changed(&git, "A", "HEAD", comes)?;
        let outside = outside_of_a_sparse_checkout(&git, &new)?;
        let mut reserved = Self {
            names: Vec::new(),
            folders: Vec::new(),
        };
        for path in new.iter().filter(|path| !outside.contains(*path)) {
            reserved.take(root, Path::new(path))?;
        }
        Ok(reserved)
    }

    fn take(&mut self, root: &Path, path: &Path) -> Result<(), GitError> {
        let mut place = root.to_path_buf();
        for part in path.parent().into_iter().flat_map(Path::components) {
            place.push(part);
            match fs::create_dir(&place) {
                Ok(()) => self.folders.push(place.clone()),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) if error.kind() == ErrorKind::NotADirectory => return Ok(()),
                Err(error) => return Err(error.into()),
            }
        }
        let place = root.join(path);
        let made = DirBuilder::new().mode(NOBODY_WRITES_THERE).create(&place);
        match made {
            Ok(()) => self.names.push(place),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                if is_an_empty_folder(&place) {
                    self.names.push(place);
                }
            }
            Err(error) if error.kind() == ErrorKind::NotADirectory => {}
            Err(error) => return Err(error.into()),
        }
        Ok(())
    }
}

impl Drop for Reserved {
    fn drop(&mut self) {
        let folders = self.folders.iter().rev();
        for place in self.names.iter().chain(folders) {
            let _ = fs::remove_dir(place);
        }
    }
}

fn is_an_empty_folder(place: &Path) -> bool {
    fs::symlink_metadata(place).is_ok_and(|found| found.is_dir())
        && fs::read_dir(place).is_ok_and(|mut entries| entries.next().is_none())
}
