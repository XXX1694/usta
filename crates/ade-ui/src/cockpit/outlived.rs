use std::path::Path;
use std::time::Duration;

use ade_git::{Halfway, Passing};
use gpui_kit::{AppContext as _, Context};

use super::Cockpit;
use super::git::GitView;
use super::review::GitNote;
use crate::sight;
use crate::toasts::SESSION_NOTE;

const ASKS_EVERY: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    branch: Option<String>,
    head: Option<String>,
    ahead: u32,
    has_server: bool,
    has_conflicts: bool,
    under_way: Option<Halfway>,
}

impl Mark {
    fn of(view: &GitView) -> Self {
        Self {
            branch: view.snapshot.branch.clone(),
            head: view.snapshot.head.clone(),
            ahead: view.snapshot.ahead,
            has_server: view.remote,
            has_conflicts: view.snapshot.has_conflicts(),
            under_way: view.under_way,
        }
    }
}

impl Cockpit {
    pub(super) fn finish_review(
        &mut self,
        root: &Path,
        note: Option<GitNote>,
        cx: &mut Context<Self>,
    ) {
        self.reviews.passing.remove(root);
        if note.as_ref().is_some_and(GitNote::only_tells) {
            let (place, told) = (root.to_owned(), note.clone());
            let passes = cx.spawn(async move |this, cx| {
                cx.background_executor().timer(SESSION_NOTE).await;
                this.update(cx, |this, cx| {
                    this.reviews
                        .notes
                        .retain(|(noted, note)| *noted != place || Some(note) != told.as_ref());
                    cx.notify();
                })
                .ok();
            });
            self.reviews.passing.insert(root.to_owned(), passes);
        }
        self.reviews.finish(root, note);
    }

    pub(super) fn weigh_the_note(&mut self, root: &Path, view: &GitView) {
        let mark = Mark::of(view);
        let notes = &mut self.reviews.notes;
        let Some(at) = notes.iter().position(|(noted, _)| noted == root) else {
            return;
        };
        let note = &mut notes[at].1;
        if !note.failed() {
            return;
        }
        match &note.mark {
            None => note.mark = Some(mark),
            Some(before) if *before != mark => {
                notes.remove(at);
            }
            Some(_) => {}
        }
    }

    pub(super) fn wait_until_it_passes(
        &mut self,
        root: &Path,
        passing: Option<Passing>,
        cx: &mut Context<Self>,
    ) {
        self.reviews.waits.remove(root);
        let Some(passing) = passing else {
            return;
        };
        let place = root.to_owned();
        let waits = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(ASKS_EVERY).await;
                cx.update(sight::returns).await;
                let asked = passing.clone();
                let is_over = cx.background_spawn(async move { asked.is_over() }).await;
                let goes_on = this.update(cx, |this, cx| {
                    let stands = this.reviews.notes.iter().any(|(noted, note)| {
                        let fault = note.fault.as_ref();
                        *noted == place
                            && fault.is_some_and(|fault| fault.passing.as_ref() == Some(&passing))
                    });
                    if stands && is_over {
                        this.reviews.notes.retain(|(noted, _)| *noted != place);
                        cx.notify();
                    }
                    stands && !is_over
                });
                if !goes_on.unwrap_or(false) {
                    return;
                }
            }
        });
        self.reviews.waits.insert(root.to_owned(), waits);
    }
}
