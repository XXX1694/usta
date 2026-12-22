use std::path::Path;

use ade_core::SessionId;
use ade_git::{GitError, Reverted};
use gpui_kit::{AppContext as _, Context};

use super::review::{GitNote, sentence, shown_in};
use super::{Cockpit, Trouble};

const BROUGHT_BACK: &str = "Brought back.";
const NOT_BROUGHT_BACK: &str = "Could not undo";

fn explain(error: &GitError, root: &Path, reverted: &Reverted) -> String {
    let why = match error {
        GitError::Stale => "The file changed since.".to_owned(),
        other => sentence(&other.to_string()),
    };
    format!(
        "{why} The old text is still in {}",
        shown_in(root, &reverted.backup)
    )
}

impl Cockpit {
    pub fn undo_revert(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let Some(root) = self.git_root_of(session) else {
            return;
        };
        let Some(reverted) = self.git_note(session).and_then(|note| note.undo.clone()) else {
            return;
        };
        if !self.begin_review(&root) {
            return;
        }
        let (folder, taken) = (root.clone(), reverted.clone());
        let job = cx.background_spawn(async move { ade_git::restore(&folder, &taken) });
        cx.spawn(async move |this, cx| {
            let done = job.await;
            this.update(cx, |this, cx| {
                let note = match done {
                    Ok(()) => Some(GitNote {
                        text: BROUGHT_BACK.to_owned(),
                        failed: false,
                        undo: None,
                    }),
                    Err(error) => {
                        let why = explain(&error, &root, &reverted);
                        let key = format!("undo-{}", root.display());
                        this.report(Trouble::new(key, NOT_BROUGHT_BACK, why), cx);
                        None
                    }
                };
                this.finish_review(&root, note);
                this.refresh_git(&root, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}
