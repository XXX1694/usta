use ade_core::{EventId, SessionId, TaskSession};
use ade_git::FileDiff;
use chrono::{DateTime, Utc};
use gpui_kit::{Context, Task};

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
}

impl Cockpit {
    pub fn edits_of_a_request(&self, session: &TaskSession) -> Option<&OfRequest> {
        let shown = self.of_requests.shown.as_ref();
        shown.filter(|shown| shown.session == session.id)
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
                Some(this.edits_between(session, points, cx))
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

    pub fn shows_the_edits_of_now(&mut self, cx: &mut Context<Self>) {
        self.of_requests.rests = None;
        if self.of_requests.shown.take().is_some() {
            cx.notify();
        }
    }
}
