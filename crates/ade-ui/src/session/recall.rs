use ade_core::{TimelineItem, TracePayload};
use gpui_kit::{Context, Window};

use super::SessionView;
use crate::cockpit::is_said_by_usta;

pub(super) struct Recall {
    back: usize,
    text: String,
}

impl SessionView {
    pub(super) fn recall_older(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let back = match self.recalling(cx) {
            Some(back) => back + 1,
            None if !self.goal.mode && self.has_nothing_at_all(cx) => {
                if self.takes_the_last_from_the_queue(window, cx) {
                    return true;
                }
                0
            }
            None => return false,
        };
        match self.earlier_prompts(cx).into_iter().nth(back) {
            Some(text) => self.show_recalled(back, text, window, cx),
            None => return back > 0,
        }
        true
    }

    pub(super) fn brings_the_sent_one_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_free = !self.goal.mode && self.has_nothing_at_all(cx);
        if !is_free && self.recalling(cx).is_none() {
            return;
        }
        if let Some(text) = self.earlier_prompts(cx).into_iter().next() {
            self.show_recalled(0, text, window, cx);
        }
    }

    fn takes_the_last_from_the_queue(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let last = self.last_in_the_queue();
        let last = last.map(|(id, text)| (id, text.to_owned()));
        let Some((session, (id, text))) = self.shown.zip(last) else {
            return false;
        };
        self.unqueue(session, id, cx);
        self.recall = None;
        self.tells_the_way_up = None;
        self.slash.closed = Some(text.clone());
        self.write(text, window, cx);
        true
    }

    pub(super) fn recall_newer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(back) = self.recalling(cx) else {
            return false;
        };
        let newer = back.checked_sub(1).and_then(|back| {
            let text = self.earlier_prompts(cx).into_iter().nth(back)?;
            Some((back, text))
        });
        match newer {
            Some((back, text)) => self.show_recalled(back, text, window, cx),
            None => {
                self.recall = None;
                self.write(String::new(), window, cx);
                cx.notify();
            }
        }
        true
    }

    fn recalling(&self, cx: &Context<Self>) -> Option<usize> {
        let recall = self.recall.as_ref()?;
        let composer = self.composer.read(cx);
        let untouched = composer.value() == recall.text && composer.cursor() == recall.text.len();
        untouched.then_some(recall.back)
    }

    fn show_recalled(
        &mut self,
        back: usize,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.write(text, window, cx);
        let text = self.composer.read(cx).value().to_string();
        self.tells_the_way_up = None;
        self.slash.closed = Some(text.clone());
        self.recall = Some(Recall { back, text });
        cx.notify();
    }

    fn earlier_prompts(&self, cx: &Context<Self>) -> Vec<String> {
        let timeline = self
            .shown
            .and_then(|session| self.cockpit.read(cx).state().timeline(session));
        let Some(timeline) = timeline else {
            return Vec::new();
        };
        let mut prompts: Vec<String> = timeline
            .items()
            .iter()
            .rev()
            .filter_map(|item| match item {
                TimelineItem::Prompt(event) if is_said_by_usta(event) => None,
                TimelineItem::Prompt(event) => match &event.payload {
                    TracePayload::Text { text } => Some(text.clone()),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        let session = self.shown.into_iter();
        let earlier = session.flat_map(|session| self.cockpit.read(cx).earlier_prompts(session));
        prompts.extend(earlier.map(str::to_owned));
        prompts.dedup();
        prompts
    }
}
