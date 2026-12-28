use std::path::Path;

use ade_core::SessionId;
use ade_git::{GitError, Reverted};
use ade_words as say;
use gpui_kit::{AppContext as _, Context};

use super::review::{GitNote, sentence, shown_in};
use super::{Cockpit, Trouble};

fn explain(error: &GitError, root: &Path, reverted: &Reverted) -> String {
    let why = match error {
        GitError::Stale => say::cockpit::changed_since().to_owned(),
        other => sentence(&other.to_string()),
    };
    say::cockpit::old_text_is_in(why, shown_in(root, &reverted.backup))
}

impl Cockpit {
    pub fn undo_revert(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let Some(root) = self.git_root_of(session) else {
            return;
        };
        let Some(reverted) = self.git_note(session).and_then(|note| note.undo.clone()) else {
            return;
        };
        if !self.begin_review(&root, None) {
            return;
        }
        let (folder, taken) = (root.clone(), reverted.clone());
        let job = cx.background_spawn(async move { ade_git::restore(&folder, &taken) });
        cx.spawn(async move |this, cx| {
            let done = job.await;
            this.update(cx, |this, cx| {
                let note = match done {
                    Ok(()) => {
                        this.a_person_reverted(session, cx);
                        Some(GitNote::said(say::cockpit::restored()))
                    }
                    Err(error) => {
                        let why = explain(&error, &root, &reverted);
                        let key = format!("undo-{}", root.display());
                        this.report(Trouble::new(key, say::cockpit::could_not_undo(), why), cx);
                        None
                    }
                };
                this.finish_review(&root, note, cx);
                this.refresh_git(&root, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}
