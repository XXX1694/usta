use ade_core::{ContextUsage, EventBus};

use super::Live;
use crate::describe::shorten;
use crate::event::HookKind;
use crate::transcript::{Entry, Tail};

const TITLE: usize = 72;

pub(super) fn settles(kind: &HookKind) -> bool {
    matches!(
        kind,
        HookKind::PreToolUse(_)
            | HookKind::PostToolUse { .. }
            | HookKind::PostToolUseFailure { .. }
            | HookKind::Stop { .. }
            | HookKind::SessionEnd { .. }
    )
}

impl Live {
    pub(super) fn follow(&mut self, fresh: bool) {
        let Some(path) = self.session.transcript.clone() else {
            return;
        };
        if self.tail.as_ref().is_some_and(|tail| tail.path() == path) {
            return;
        }
        if fresh {
            self.has_no_goal_yet();
        }
        self.tail = Some(if fresh {
            Tail::from_start(path)
        } else {
            Tail::from_end(path)
        });
    }

    pub(super) async fn catch_up(&mut self, bus: &EventBus) {
        let Some(mut tail) = self.tail.take() else {
            return;
        };
        let read = tokio::task::spawn_blocking(move || {
            let entries = tail.read();
            (tail, entries)
        })
        .await;
        match read {
            Ok((tail, Ok(entries))) => {
                self.tail = Some(tail);
                self.reconcile(entries, bus);
            }
            Ok((tail, Err(error))) => {
                tracing::debug!(%error, path = %tail.path().display(), "the transcript could not be read");
                self.tail = Some(tail);
            }
            Err(error) => tracing::warn!(%error, "the transcript reader stopped"),
        }
    }

    fn reconcile(&mut self, entries: Vec<Entry>, bus: &EventBus) {
        for entry in entries {
            match entry {
                Entry::Title(title) => self.session.title = shorten(&title, TITLE),
                Entry::Usage { used_tokens } => {
                    if let Some(window) = self.window.filter(|_| !self.status_seen) {
                        self.session.context = Some(ContextUsage {
                            used_tokens: used_tokens.min(window),
                            window_tokens: window,
                        });
                    }
                }
                Entry::Note(note) => self.takes_the_cost(&note, bus),
                Entry::Phone(link, at) => self.reads_of_a_link(link, at),
                Entry::Goal(news) => self.hears_of_the_goal(news),
                Entry::Text(text) => {
                    if !self.streamed {
                        self.say(&text, bus);
                    }
                }
            }
        }
    }
}
