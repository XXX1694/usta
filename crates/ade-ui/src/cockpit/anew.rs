use gpui_kit::Context;

use super::Cockpit;

impl Cockpit {
    pub(super) fn says_it_anew(&mut self, cx: &mut Context<Self>) {
        self.reviews.says_it_anew();
        self.state.teams.says_it_anew(&self.state.timelines);
        cx.notify();
    }
}
