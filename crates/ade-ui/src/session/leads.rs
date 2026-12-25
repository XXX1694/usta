use ade_core::EventId;
use gpui_kit::App;

use super::{SessionView, notice};

impl SessionView {
    pub(crate) fn leads(&self, cx: &App) -> bool {
        let cockpit = self.cockpit.read(cx);
        let Some(session) = cockpit.selected_session() else {
            return false;
        };
        let repairs = notice::stands(cockpit, session, cx)
            .is_some_and(|stands| stands.acts.main.is_some() && !stands.acts.rests);
        let judges = self.judging_of(session.id, cx).is_some();
        cockpit.has_open_card(session.id) || repairs || judges || !self.has_nothing_to_say(cx)
    }

    pub(super) fn card_leads(&self, card: EventId, cx: &App) -> bool {
        let state = self.cockpit.read(cx).state();
        let timeline = self.shown.and_then(|id| state.timeline(id));
        let last = timeline.and_then(|timeline| timeline.awaiting_user());
        !self.is_behind() && last.is_some_and(|last| last.key() == card)
    }
}
