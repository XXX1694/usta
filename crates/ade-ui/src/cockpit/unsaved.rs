use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::timeline::file_name;
use ade_core::{SessionId, TaskSession};
use ade_git::GitError;
use ade_words as say;
use gpui_kit::Context;

use super::{Cockpit, GitView};

pub(crate) struct ToSave {
    pub(crate) files: Vec<PathBuf>,
    seen: Arc<GitView>,
}

fn name_in(root: &Path, file: &Path) -> Option<String> {
    let real = ade_files::real_name(file);
    let inside = real.strip_prefix(root.canonicalize().ok()?).ok()?;
    Some(inside.to_str()?.to_owned())
}

pub(crate) fn unsaved_told(files: &[PathBuf]) -> Option<String> {
    let first = files.first()?.to_string_lossy();
    let told = say::code::tab_unsaved(file_name(&first));
    Some(match files.len() {
        1 => told,
        many => format!("{told} · {}", say::project::and_more_files(many - 1)),
    })
}

impl ToSave {
    fn goes_from_the_index(&self, name: &str) -> bool {
        let merging = self.seen.merging.as_ref();
        let is_settled = merging.is_some_and(|it| it.settled.iter().any(|path| path == name));
        let mut known = self.seen.snapshot.files.iter();
        let was_staged_whole = known.any(|file| {
            let is_whole = file.staged.is_some() && file.unstaged.is_none();
            file.path == name && is_whole && !file.is_conflicted()
        });
        is_settled || was_staged_whole
    }

    pub(super) fn as_saved(&self) -> Result<GitView, GitError> {
        let root = &self.seen.snapshot.root;
        let names = self.files.iter().filter_map(|file| name_in(root, file));
        let names: Vec<String> = names.collect();
        let is_saved = |path: &str| names.iter().any(|name| name == path);
        let mut seen = GitView::clone(&self.seen);
        for name in names.iter().filter(|name| self.goes_from_the_index(name)) {
            ade_git::stage(root, name)?;
        }
        let files = ade_git::changes(root)?.into_iter();
        let statuses = ade_git::snapshot(root)?.files.into_iter();
        seen.files.retain(|file| !is_saved(&file.path));
        seen.files.extend(files.filter(|file| is_saved(&file.path)));
        let known = &mut seen.snapshot.files;
        known.retain(|file| !is_saved(&file.path));
        known.extend(statuses.filter(|file| is_saved(&file.path)));
        Ok(seen)
    }
}

impl Cockpit {
    pub fn unsaved_files(&self) -> &[PathBuf] {
        self.sharing.unsaved()
    }

    pub(crate) fn has_unsaved_files(&mut self, files: Vec<PathBuf>, cx: &mut Context<Self>) {
        if self.sharing.are_unsaved(files) {
            cx.notify();
        }
    }

    fn depth_over(&self, session: &TaskSession, path: &Path) -> Option<usize> {
        let root = &self.git_of(session)?.snapshot.root;
        let is_inside = path.starts_with(&session.project_root) || path.starts_with(root);
        is_inside.then(|| root.components().count())
    }

    pub(crate) fn unsaved_in(&self, session: SessionId) -> Vec<PathBuf> {
        let Some(session) = self.state.session(session) else {
            return Vec::new();
        };
        let is_here = |path: &&PathBuf| {
            let own = self.depth_over(session, path);
            let mut others = self.state.sessions().iter();
            own.is_some() && others.all(|other| self.depth_over(other, path) <= own)
        };
        let files = self.unsaved_files().iter();
        files.filter(is_here).cloned().collect()
    }

    pub(crate) fn to_save_in(&self, session: SessionId) -> Option<ToSave> {
        let seen = Arc::clone(self.git_of(self.state.session(session)?)?);
        let files = self.unsaved_in(session);
        (!files.is_empty()).then_some(ToSave { files, seen })
    }
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, said_in};

    use super::*;

    #[test]
    fn files_that_are_not_saved_are_counted_as_files() {
        let told = |files: &[&str], tongue| {
            let files: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
            said_in(tongue, || unsaved_told(&files)).unwrap()
        };
        let three = ["/shop/a.dart", "/shop/b.dart", "/shop/c.dart"];
        assert_eq!(told(&three[..1], Tongue::Russian), "a.dart, не сохранено");
        assert_eq!(
            told(&three[..2], Tongue::Russian),
            "a.dart, не сохранено · и ещё 1 файл"
        );
        assert_eq!(
            told(&three, Tongue::English),
            "a.dart, not saved · and 2 more files"
        );
    }
}
