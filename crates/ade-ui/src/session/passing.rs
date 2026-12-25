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
