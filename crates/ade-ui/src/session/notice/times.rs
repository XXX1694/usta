use std::time::Duration;

use ade_core::{TaskSession, time};
use chrono::{DateTime, Utc};
use gpui_kit::{Context, Task};

use super::stands::{Stands, news_due};
use crate::session::SessionView;

const MINUTE: i64 = 60_000;
const JUST_AFTER: i64 = 50;

#[derive(Default)]
pub(super) struct Minutes {
    due: Option<DateTime<Utc>>,
    _timer: Option<Task<()>>,
}

impl SessionView {
    pub(super) fn keep_the_minutes(
        &mut self,
        session: &TaskSession,
        stands: &Stands,
        cx: &Context<Self>,
    ) {
        let now = time::now();
        let resets = session
            .trouble
            .as_ref()
            .filter(|_| stands.acts.rests || !session.is_active())
            .and_then(|trouble| trouble.left(now));
        let quiet = news_due(session)
            .is_some()
            .then_some(chrono::TimeDelta::minutes(1));
        match resets.or(quiet) {
            Some(left) => {
                let rest = (left.num_milliseconds() - 1).rem_euclid(MINUTE) + 1;
                self.wake_at(now + chrono::TimeDelta::milliseconds(rest + JUST_AFTER), cx);
            }
            None => self.notice.minutes = Minutes::default(),
        }
    }

    pub(in crate::session) fn wait_for_news(&mut self, session: &TaskSession, cx: &Context<Self>) {
        if let Some(due) = news_due(session).filter(|due| *due > time::now()) {
            self.wake_at(due + chrono::TimeDelta::milliseconds(JUST_AFTER), cx);
        }
    }

    fn wake_at(&mut self, at: DateTime<Utc>, cx: &Context<Self>) {
        let minutes = &mut self.notice.minutes;
        let now = time::now();
        if minutes.due.is_some_and(|due| due > now && due <= at) {
            return;
        }
        let pause = (at - now).to_std().unwrap_or(Duration::ZERO);
        minutes.due = Some(at);
        minutes._timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(pause).await;
            this.update(cx, |view, cx| {
                view.notice.minutes.due = None;
                cx.notify();
            })
            .ok();
        }));
    }
}
