use std::collections::HashMap;

use ade_core::{EventId, SessionId, TaskSession};
use ade_git::{Checkpoints, FileDiff, GitError};
use chrono::{DateTime, Utc};
use gpui_kit::{AppContext as _, Context, Task};

use super::{Cockpit, PanelTab};
use crate::closed::Part;
use crate::tokens::waits;

#[derive(Clone, Debug)]
pub enum Read {
    Goes,
    Done(Vec<FileDiff>),
    Failed,
}

#[derive(Clone, Debug)]
pub struct OfRequest {
    session: SessionId,
    pub request: EventId,
    pub at: DateTime<Utc>,
    pub edits: Read,
}

#[derive(Default)]
pub(super) struct OfRequests {
    shown: Option<OfRequest>,
    rests: Option<Task<()>>,
    staged: HashMap<EventId, Vec<FileDiff>>,
}

impl Cockpit {
    pub fn edits_of_a_request(&self, session: &TaskSession) -> Option<&OfRequest> {
        let shown = self.of_requests.shown.as_ref();
        shown.filter(|shown| shown.session == session.id)
    }

    pub fn stages_the_edits(&mut self, all: HashMap<EventId, Vec<FileDiff>>) {
        self.of_requests.staged = all;
    }

    pub fn shows_the_edits_of(
        &mut self,
        (request, at): (EventId, DateTime<Utc>),
        cx: &mut Context<Self>,
    ) {
        let is_open = Part::Line.is_open() && self.panel_shown();
        let is_open = is_open && self.panel_tab() == PanelTab::Changes;
        let Some(session) = self.selected.filter(|_| is_open) else {
            return;
        };
        self.of_requests.rests = Some(cx.spawn(async move |this, cx| {
            let clock = cx.background_executor().clone();
            clock.timer(waits::THE_HAND_RESTS).await;
            let asked = this.update(cx, |this, cx| {
                if let Some(files) = this.of_requests.staged.get(&request) {
                    let edits = Read::Done(files.clone());
                    this.of_requests.shown = Some(OfRequest {
                        session,
                        request,
                        at,
                        edits,
                    });
                    cx.notify();
                    return None;
                }
                let points = this.points_around(session, at);
                let Some(points) = points else {
                    this.shows_the_edits_of_now(cx);
                    return None;
                };
                let was = this.of_requests.shown.take();
                let edits = was.filter(|was| was.request == request);
                this.of_requests.shown = Some(OfRequest {
                    session,
                    request,
                    at,
                    edits: edits.map_or(Read::Goes, |was| was.edits),
                });
                cx.notify();
                Some(this.edits_between_points(session, points, cx))
            });
            let Ok(Some(read)) = asked else { return };
            let read = read.await;
            this.update(cx, |this, cx| {
                let shown = this.of_requests.shown.as_mut();
                if let Some(shown) = shown.filter(|shown| shown.request == request) {
                    shown.edits = match read {
                        Ok(files) => Read::Done(files),
                        Err(error) => {
                            tracing::warn!(kind = %error.in_short(), "the edits of a request were not read");
                            Read::Failed
                        }
                    };
                    cx.notify();
                }
            })
            .ok();
        }));
    }

    fn edits_between_points(
        &self,
        session: SessionId,
        (from, to): (String, String),
        cx: &Context<Self>,
    ) -> Task<Result<Vec<FileDiff>, GitError>> {
        let folder = self.state.session(session);
        let folder = folder.map(|known| known.project_root.clone());
        cx.background_spawn(async move {
            let folder = folder.ok_or_else(|| GitError::InvalidName(session.to_string()))?;
            Checkpoints::of(&folder, &session.to_string())?.edits_between_points(&from, &to)
        })
    }

    pub fn shows_the_edits_of_now(&mut self, cx: &mut Context<Self>) {
        self.of_requests.rests = None;
        if self.of_requests.shown.take().is_some() {
            cx.notify();
        }
    }
}
