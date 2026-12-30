use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use ade_core::SessionId;
use ade_git::{ChangeKind, GitError};
use ade_project::{CONFIG_FILE, OwnConfigs};
use gpui_kit::{AppContext as _, Context};

use super::GitView;
use crate::cockpit::Cockpit;

fn is_a_config(path: &str) -> bool {
    Path::new(path).ends_with(CONFIG_FILE)
}

impl GitView {
    pub fn set_aside(&self) -> Option<&str> {
        let is_listed = |path: &str| self.files.iter().any(|file| file.path == path);
        let mut known = self.snapshot.files.iter().map(|file| file.path.as_str());
        known.find(|path| is_a_config(path) && !is_listed(path))
    }

    fn without_the_configs_of(mut self, own: &OwnConfigs) -> Self {
        let root = self.snapshot.root.clone();
        self.files.retain(|file| {
            let is_new = file.kind == ChangeKind::Untracked && !file.staged;
            !(is_new && is_a_config(&file.path) && own.wrote(&root.join(&file.path)))
        });
        self
    }
}

impl Cockpit {
    fn configs_to_set_aside(&self, root: &Path) -> Option<OwnConfigs> {
        let home = self.home()?;
        (!self.gits.along.contains(root)).then(|| OwnConfigs::at(&home))
    }

    fn previous_new_files(&self, root: &Path) -> HashSet<String> {
        let tracked = self.gits.roots.get(root);
        let view = tracked.and_then(|tracked| tracked.view.as_ref());
        let mut paths: HashSet<String> = view
            .into_iter()
            .flat_map(|view| &view.files)
            .filter(|file| file.kind == ChangeKind::Untracked)
            .map(|file| file.path.clone())
            .collect();
        let here: Vec<_> = self
            .state
            .sessions()
            .iter()
            .filter(|session| session.project_root == *root)
            .map(|session| session.id)
            .collect();
        paths.extend(self.sharing.new_files_still_open(&here));
        paths
    }

    pub(super) fn reading_of(
        &self,
        root: &Path,
    ) -> impl FnOnce() -> Result<(GitView, HashSet<String>), GitError> + Send + use<> {
        let previous_new = self.previous_new_files(root);
        let (folder, own) = (root.to_owned(), self.configs_to_set_aside(root));
        move || {
            let view = GitView::read(&folder)?;
            let view = match own {
                Some(own) => view.without_the_configs_of(&own),
                None => view,
            };
            let still = |path: &String| view.files.iter().any(|file| file.path == *path);
            let gone = previous_new
                .into_iter()
                .filter(|path| !still(path))
                .filter(|path| fs::symlink_metadata(folder.join(path)).is_err())
                .collect();
            Ok((view, gone))
        }
    }

    pub fn takes_the_config_along(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if let Some(root) = self.git_root_of(session) {
            self.gits.along.insert(root.clone());
            self.refresh_git(&root, cx);
        }
    }

    pub fn was_written_by_usta(&self, session: SessionId, path: &str) -> bool {
        let session = self.state.session(session).filter(|_| is_a_config(path));
        let view = session.and_then(|session| self.git_of(session));
        view.is_some_and(|view| self.gits.ours.contains(&view.snapshot.root.join(path)))
    }

    pub(super) fn looks_who_wrote_the_config(&mut self, root: &Path, cx: &mut Context<Self>) {
        let tracked = self.gits.roots.get(root);
        let Some(view) = tracked.and_then(|tracked| tracked.view.as_ref()) else {
            return;
        };
        let configs = view.files.iter().filter(|file| is_a_config(&file.path));
        let configs = configs.map(|file| view.snapshot.root.join(&file.path));
        let configs: Vec<PathBuf> = configs.collect();
        let Some(home) = self.home().filter(|_| !configs.is_empty()) else {
            return;
        };
        let looks = cx.background_spawn(async move {
            let own = OwnConfigs::at(&home);
            let told = configs.into_iter().map(|file| (own.wrote(&file), file));
            told.partition::<Vec<_>, _>(|(is_ours, _)| *is_ours)
        });
        cx.spawn(async move |this, cx| {
            let (ours, others) = looks.await;
            this.update(cx, |this, cx| {
                let known: HashSet<PathBuf> = this.gits.ours.clone();
                for (_, file) in others {
                    this.gits.ours.remove(&file);
                }
                this.gits
                    .ours
                    .extend(ours.into_iter().map(|(_, file)| file));
                if this.gits.ours != known {
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}
