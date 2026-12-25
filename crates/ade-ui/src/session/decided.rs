use ade_core::{EventId, TimelineItem};
use gpui_kit::{Context, Window};

use super::SessionView;
use super::items::body_of;
use crate::decisions;

impl SessionView {
    pub fn keep_decision(&mut self, event: EventId, window: &mut Window, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        if let Some(kept) = cockpit.decided_at(event).cloned() {
            self.cockpit.update(cx, |cockpit, cx| {
                cockpit.show_decision(kept.project, kept.decision.file.clone(), cx);
            });
            return;
        }
        let said = self.shown.and_then(|session| {
            let timeline = cockpit.state().timeline(session)?;
            let text = body_of(timeline.event(event)?);
            decisions::said_in(cockpit, session, event, text)
        });
        if let Some(said) = said {
            decisions::ask(&self.cockpit, said, window, cx);
        }
    }

    pub fn keep_the_last_decision(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let timeline = self.shown.and_then(|shown| cockpit.state().timeline(shown));
        let Some(timeline) = timeline else {
            return;
        };
        let here = self.feed_stop();
        let is_said =
            |item: &&TimelineItem| matches!(item, TimelineItem::Text(_) | TimelineItem::Prompt(_));
        let said = timeline.items().iter().filter(is_said);
        let stands = said.clone().find(|item| Some(item.key()) == here);
        let last = || {
            said.rev()
                .find(|item| matches!(item, TimelineItem::Text(_)))
        };
        if let Some(event) = stands.or_else(last).map(TimelineItem::key) {
            self.keep_decision(event, window, cx);
        }
    }
}
