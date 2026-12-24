use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use ade_core::enclosed::{self, Opened};
use ade_core::{SessionId, Store, Unsent};
use gpui_kit::{AppContext as _, Context, Task, Window};

use super::SessionView;

const REST_OF_THE_HANDS: Duration = Duration::from_millis(400);

#[derive(Default)]
pub(super) struct Keeping {
    changed: HashSet<SessionId>,
    writes: bool,
    _writer: Option<Task<()>>,
}

fn write(store: &Store, unsent: &HashMap<SessionId, Unsent>) {
    for (session, words) in unsent {
        if let Err(error) = store.keep_unsent(*session, words) {
            tracing::warn!(%error, "words nobody sent yet were not stored");
        }
    }
}

impl SessionView {
    fn unsent_in(&self, session: SessionId, cx: &Context<Self>) -> Unsent {
        let (text, is_goal) = match self.shown == Some(session) {
            true => (self.composer.read(cx).value().to_string(), self.goal.mode),
            false => self.drafts.of(session),
        };
        Unsent {
            text: self.with_its_files(session, &text, cx),
            is_goal,
            queued: self.queued(session),
        }
    }

    fn taken_down(
        &mut self,
        cx: &Context<Self>,
    ) -> Option<(Arc<Store>, HashMap<SessionId, Unsent>)> {
        let store = self.cockpit.read(cx).store()?;
        let changed = std::mem::take(&mut self.keeping.changed);
        let words: HashMap<SessionId, Unsent> = changed
            .into_iter()
            .map(|session| (session, self.unsent_in(session, cx)))
            .collect();
        (!words.is_empty()).then_some((store, words))
    }

    pub(super) fn keep_unsent(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if self.cockpit.read(cx).store().is_none() {
            return;
        }
        self.keeping.changed.insert(session);
        if self.keeping.writes {
            return;
        }
        self.keeping.writes = true;
        self.keeping._writer = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(REST_OF_THE_HANDS).await;
                let taken = this.update(cx, |view, cx| {
                    let taken = view.taken_down(cx);
                    view.keeping.writes = taken.is_some();
                    taken
                });
                let Ok(Some((store, words))) = taken else {
                    return;
                };
                cx.background_spawn(async move { write(&store, &words) })
                    .await;
            }
        }));
    }

    pub(super) fn keep_all_unsent(&mut self, cx: &mut Context<Self>) {
        let known = self.cockpit.read(cx).state().sessions();
        let sessions: Vec<SessionId> = known.iter().map(|session| session.id).collect();
        for session in sessions {
            self.keep_unsent(session, cx);
        }
    }

    pub(super) fn save_unsent(
        &mut self,
        cx: &mut Context<Self>,
    ) -> impl Future<Output = ()> + 'static + use<> {
        let taken = self.taken_down(cx);
        let written =
            taken.map(|(store, words)| cx.background_spawn(async move { write(&store, &words) }));
        async move {
            if let Some(written) = written {
                written.await;
            }
        }
    }

    pub(super) fn take_back_unsent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let kept = self.cockpit.update(cx, |cockpit, _| cockpit.take_unsent());
        for (session, unsent) in kept {
            self.queue_again(session, &unsent.queued, cx);
            let is_shown = self.shown == Some(session);
            if !is_shown {
                let Opened { words, files } = enclosed::opened(&unsent.text);
                self.drafts
                    .take_back(session, words.to_owned(), unsent.is_goal);
                if self.shelf.files(session).is_empty() {
                    self.place_files(session, &files, cx);
                }
            } else if self.has_nothing_to_say(cx) {
                self.goal.mode = unsent.is_goal;
                self.write(unsent.text, window, cx);
            }
        }
    }
}
