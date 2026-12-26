use std::collections::HashSet;
use std::path::{Path, PathBuf};

use ade_core::SessionId;
use ade_project::{CONFIG_FILE, OwnConfigs};
use gpui_kit::{AppContext as _, Context};

use crate::cockpit::Cockpit;

fn is_a_config(path: &str) -> bool {
    Path::new(path).ends_with(CONFIG_FILE)
}

impl Cockpit {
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
