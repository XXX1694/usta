use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{SessionId, StoreError};
use gpui_kit::{AppContext as _, Context};

use super::Cockpit;

impl Cockpit {
    pub(in crate::cockpit) fn learns_the_edits(&mut self, root: &Path, cx: &mut Context<Self>) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let here = self.state.sessions().iter();
        let here = here.filter(|session| session.project_root == root && session.slot.is_none());
        let here: Vec<SessionId> = here.map(|session| session.id).collect();
        let here = here
            .into_iter()
            .filter(|id| self.sharing.learnt.insert(*id));
        let new: Vec<SessionId> = here.collect();
        if new.is_empty() {
            return;
        }
        let read = cx.background_spawn({
            let new = new.clone();
            async move {
                let edits = new
                    .into_iter()
                    .map(|id| Ok::<_, StoreError>((id, store.last_edits(id)?)));
                edits.collect::<Result<Vec<_>, StoreError>>()
            }
        });
        let root = root.to_owned();
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| match read {
                Ok(edits) => {
                    for (id, files) in edits {
                        for (path, at) in files {
                            this.sharing.note_an_edit(id, &path, at);
                        }
                    }
                    this.lands_what_is_known(&root);
                    cx.notify();
                }
                Err(error) => {
                    this.sharing.learnt.retain(|id| !new.contains(id));
                    tracing::warn!(%error, "whose changes lie in the folder is not known");
                }
            })
            .ok();
        })
        .detach();
    }

    pub(in crate::cockpit) fn roots_read(&self) -> Vec<PathBuf> {
        let roots = self.gits.roots.iter();
        let read = roots.filter(|(_, tracked)| tracked.view.is_some());
        read.map(|(root, _)| root.clone()).collect()
    }

    fn lands_what_is_known(&mut self, root: &Path) {
        let tracked = self.gits.roots.get(root);
        if let Some(view) = tracked
            .and_then(|tracked| tracked.view.as_ref())
            .map(Arc::clone)
        {
            self.lands_the_edits(root, &view, &HashSet::new());
        }
    }
}
