use ade_core::{EventId, TimelineItem};
use gpui_kit::base::TextSelection;
use gpui_kit::{Context, Window};

use super::SessionView;
use super::items::body_of;
use crate::decisions;

impl SessionView {
    pub fn keep_decision(&mut self, event: EventId, window: &mut Window, cx: &mut Context<Self>) {
        let selected = TextSelection::selected_text(window, cx);
        self.keep_a_piece(event, &selected, window, cx);
    }

    pub(super) fn keep_a_piece(
        &mut self,
        event: EventId,
        selected: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.read(cx);
        if let Some(kept) = cockpit.decided_at(event).cloned() {
            self.cockpit.update(cx, |cockpit, cx| {
                cockpit.show_decision(kept.project, kept.decision.file.clone(), cx);
            });
            return;
        }
        let said = self.shown.and_then(|session| {
            let timeline = cockpit.state().timeline(session)?;
            let whole = body_of(timeline.event(event)?);
            decisions::said_in(cockpit, session, event, piece_of(whole, selected))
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

pub(super) fn piece_of<'a>(whole: &'a str, selected: &'a str) -> &'a str {
    let mut words = selected.split_whitespace().peekable();
    let is_of_it = words.peek().is_some() && words.all(|word| whole.contains(word));
    match is_of_it {
        true => selected.trim(),
        false => whole,
    }
}

#[cfg(test)]
mod tests {
    use super::piece_of;

    #[test]
    fn a_selected_piece_is_taken_and_one_of_another_message_is_not() {
        let whole = "We keep **one cart**. The rest stays.";
        assert_eq!(piece_of(whole, " one cart "), "one cart");
        assert_eq!(piece_of(whole, "two carts"), whole);
        assert_eq!(piece_of(whole, "  "), whole);
    }
}
