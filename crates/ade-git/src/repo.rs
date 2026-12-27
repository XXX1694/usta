use std::path::{Component, Path, PathBuf};

use encoding_rs::Encoding;
use gix::bstr::{BStr, ByteSlice};

use crate::error::GitError;
use crate::run;
use crate::trust::{self, Place};

pub(crate) fn open(path: &Path) -> Result<gix::Repository, GitError> {
    let repo = found(path)?;
    trust::allows(&Place::of(&repo))?;
    Ok(repo)
}

pub(crate) fn found(path: &Path) -> Result<gix::Repository, GitError> {
    let options = if run::isolated() {
        gix::open::Options::isolated()
    } else {
        gix::open::Options::default()
    };
    let repo =
        gix::discover_opts(path, Default::default(), options).map_err(|_| match path.is_dir() {
            true => GitError::NotARepository(path.to_path_buf()),
            false => GitError::NoFolder(path.to_path_buf()),
        })?;
    if repo.workdir().is_none() {
        return Err(GitError::NotARepository(path.to_path_buf()));
    }
    Ok(repo)
}

pub fn root_of(folder: &Path) -> Option<PathBuf> {
    root(&found(folder).ok()?).ok()
}

pub(crate) fn root(repo: &gix::Repository) -> Result<PathBuf, GitError> {
    let workdir = repo
        .workdir()
        .ok_or_else(|| GitError::NotARepository(repo.git_dir().to_path_buf()))?;
    Ok(workdir.canonicalize()?)
}

pub(crate) fn worktree(path: &Path) -> Result<PathBuf, GitError> {
    root(&open(path)?)
}

pub(crate) fn git_dir(repo: &gix::Repository) -> Result<PathBuf, GitError> {
    Ok(repo.git_dir().canonicalize()?)
}

pub(crate) fn common_dir(repo: &gix::Repository) -> Result<PathBuf, GitError> {
    Ok(repo.common_dir().canonicalize()?)
}

pub(crate) fn branch(repo: &gix::Repository) -> Result<Option<String>, GitError> {
    let head = repo.head()?;
    if head.is_detached() {
        return Ok(None);
    }
    Ok(head.referent_name().map(|name| text(name.shorten())))
}

pub(crate) fn is_unborn(repo: &gix::Repository) -> Result<bool, GitError> {
    Ok(repo.head()?.is_unborn())
}

pub(crate) fn text(bytes: &BStr) -> String {
    bytes.to_str_lossy().into_owned()
}

pub(crate) fn is_partial(repo: &gix::Repository) -> bool {
    let config = repo.config_snapshot();
    let promises = |name: &str| config.boolean(format!("remote.{name}.promisor").as_str());
    config.string("extensions.partialClone").is_some()
        || repo
            .remote_names()
            .iter()
            .any(|name| name.to_str().is_ok_and(|name| promises(name) == Some(true)))
}

pub(crate) fn written_in(bytes: &BStr, encoding: Option<&BStr>) -> String {
    if let Ok(plain) = std::str::from_utf8(bytes) {
        return plain.to_owned();
    }
    match encoding.and_then(|label| Encoding::for_label_no_replacement(label)) {
        Some(encoding) => encoding.decode_without_bom_handling(bytes).0.into_owned(),
        None => text(bytes),
    }
}

pub(crate) fn utf8(path: &Path) -> Result<&str, GitError> {
    path.to_str()
        .ok_or_else(|| GitError::InvalidPath(path.to_string_lossy().into_owned()))
}

pub(crate) fn relative(path: &str) -> Result<&str, GitError> {
    let mut components = Path::new(path).components().peekable();
    let plain = components.peek().is_some()
        && components.all(|part| matches!(part, Component::Normal(name) if name != ".git"));
    if plain && !path.contains('\0') {
        Ok(path)
    } else {
        Err(GitError::InvalidPath(path.to_owned()))
    }
}

pub(crate) fn revision(name: &str) -> Result<&str, GitError> {
    if name.is_empty() || name.starts_with('-') || name.contains(['\0', '\n']) {
        Err(GitError::InvalidName(name.to_owned()))
    } else {
        Ok(name)
    }
}
