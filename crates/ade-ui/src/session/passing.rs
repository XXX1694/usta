use ade_core::EventId;
use gpui_kit::{AnyElement, App, Context, Entity, Focusable as _, Window};

use super::sheet::Sheet;
use super::{SessionView, notice};
use crate::triage::{self, Triage};

impl SessionView {
    pub(crate) fn takes_part_in(&mut self, triage: &Entity<Triage>, cx: &mut Context<Self>) {
        cx.observe(triage, |_, _, cx| cx.notify()).detach();
        self.triage = Some(triage.downgrade());
    }

    pub(super) fn strip_of_the_triage(
        &self,
        sheet: Sheet,
        window: &Window,
        cx: &App,
    ) -> Option<AnyElement> {
        let triage = self.triage.as_ref()?.upgrade()?;
        triage::strip(&triage, sheet, window, cx)
    }

    pub(crate) fn reach_card(
        &mut self,
        card: EventId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.read(cx);
        let shown = cockpit.shown_session();
        let timeline = shown.and_then(|session| cockpit.state().timeline(session));
        let mut rows = timeline
            .into_iter()
            .flat_map(|it| it.items())
            .cloned()
            .enumerate();
        if let Some((row, item)) = rows.find(|(_, item)| item.key() == card) {
            self.reach(row, &item, window, cx);
        }
    }

    pub(crate) fn reach_the_notice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let session = cockpit.selected_session();
        let stands = session.and_then(|session| notice::stands(cockpit, session, cx));
        let is_answered_there = stands.is_some_and(|stands| stands.acts.main.is_some());
        let focus = match is_answered_there {
            true => self.notice.first_answer(cx),
            false => self.composer.focus_handle(cx),
        };
        window.focus(&focus, cx);
        cx.notify();
    }
}
