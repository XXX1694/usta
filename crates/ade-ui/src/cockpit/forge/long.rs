use ade_core::SessionId;
use gpui_kit::{App, Context};

use super::deeds::PrDeed;
use crate::cockpit::Cockpit;
use crate::motion::now;
use crate::tokens::waits;

impl Cockpit {
    pub(super) fn minds_how_long_it_takes(&mut self, session: SessionId, cx: &Context<Self>) {
        self.forge.deeds.since.insert(session, now(cx));
        cx.spawn(async move |this, cx| {
            let long = cx.background_executor().timer(waits::GIT_RUNS_LONG);
            long.await;
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
    }

    pub fn server_takes_long(&self, session: SessionId, cx: &App) -> Option<PrDeed> {
        let since = self.forge.deeds.since.get(&session)?;
        let is_long = now(cx).duration_since(*since) >= waits::GIT_RUNS_LONG;
        self.pr_deed(session).filter(|_| is_long)
    }
}
