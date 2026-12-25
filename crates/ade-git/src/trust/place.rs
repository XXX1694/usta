use std::fs;
use std::path::{Component, Path, PathBuf};

use gix::discover::repository;
use gix::discover::upwards::Options;

const GIT: &str = ".git";
const COMMON: &str = "commondir";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Place {
    pub(crate) git_dir: PathBuf,
    pub(crate) common: PathBuf,
    pub(crate) work_dir: Option<PathBuf>,
}

impl Place {
    pub(crate) fn of(repo: &gix::Repository) -> Self {
        Self {
            git_dir: repo.git_dir().to_path_buf(),
            common: repo.common_dir().to_path_buf(),
            work_dir: repo.workdir().map(Path::to_path_buf),
        }
    }

    pub(crate) fn around(folder: &Path) -> Option<Self> {
        let options = Options {
            cross_fs: true,
            ..Options::default()
        };
        let (found, _) = gix::discover::upwards_opts(folder, options).ok()?;
        Some(match found {
            repository::Path::LinkedWorkTree { work_dir, git_dir } => {
                Self::at(git_dir, Some(work_dir))
            }
            repository::Path::WorkTree(work_dir) => Self::at(work_dir.join(GIT), Some(work_dir)),
            repository::Path::Repository(git_dir) => Self::at(git_dir, None),
        })
    }

    pub(super) fn checked_out_at(work_dir: PathBuf) -> Option<Self> {
        let entry = work_dir.join(GIT);
        let git_dir = match entry.is_dir() {
            true => entry,
            false => gix::discover::path::from_gitdir_file(&entry).ok()?,
        };
        Some(Self::at(git_dir, Some(work_dir)))
    }

    fn at(git_dir: PathBuf, work_dir: Option<PathBuf>) -> Self {
        let told = fs::read_to_string(git_dir.join(COMMON)).ok();
        let common = told.map_or_else(|| git_dir.clone(), |told| git_dir.join(told.trim_end()));
        Self {
            git_dir,
            common,
            work_dir,
        }
    }

    pub(super) fn holds(&self, path: &Path) -> bool {
        let (path, common) = (plain(path), plain(&self.common));
        let project = common.parent().filter(|_| common.ends_with(GIT));
        let own = [
            project.map(Path::to_path_buf),
            self.work_dir.as_deref().map(plain),
            Some(common.clone()),
        ];
        own.into_iter()
            .flatten()
            .any(|folder| path.starts_with(folder))
    }
}

fn plain(path: &Path) -> PathBuf {
    let mut walked = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir if walked.file_name().is_some() => {
                walked.pop();
            }
            _ => walked.push(part),
        }
    }
    walked
}
