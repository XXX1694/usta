use std::ops::Range;

use ade_core::SessionId;
use gpui_kit::{App, Context, KeyDownEvent, Window};

use super::SessionView;
use crate::voice::{self, Page, Spot, page_of_a_text};

impl SessionView {
    pub(super) fn spot(&self, session: SessionId, cx: &Context<Self>) -> Spot {
        let (view, reads, swaps) = (cx.weak_entity(), cx.weak_entity(), cx.weak_entity());
        let is_elsewhere = move |cx: &App| {
            let shown = view.read_with(cx, |view, _| view.shown);
            shown.is_ok_and(|shown| shown != Some(session))
        };
        let kept = Page::new(
            move |cx| {
                let kept = reads.read_with(cx, |view, _| view.drafts.of(session).0);
                kept.ok()
            },
            move |range, words, _, cx| {
                let swaps = swaps.update(cx, |view, cx| {
                    view.swaps_in_the_draft(session, range, words, cx);
                });
                swaps.ok();
            },
        );
        let page = page_of_a_text(&self.composer).unless(is_elsewhere, kept);
        Spot::of_a_session(session, page)
    }

    fn swaps_in_the_draft(
        &mut self,
        session: SessionId,
        range: Range<usize>,
        words: &str,
        cx: &mut Context<Self>,
    ) {
        let (mut written, goal) = self.drafts.of(session);
        written.replace_range(range, words);
        self.drafts.put(session, written, goal);
        self.keep_unsent(session, cx);
    }

    pub(super) fn voice_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(session) = self.shown {
            let spot = self.spot(session, cx);
            voice::key_down(&spot, event, window, cx);
        }
    }

    pub fn dictates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_composer(window, cx);
        if let Some(session) = self.shown {
            voice::is_pressed(&self.spot(session, cx), window, cx);
        }
    }

    pub(super) fn leaves_the_dictation(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let spot = self.shown.map(|session| self.spot(session, cx));
        spot.is_some_and(|spot| voice::is_left_by_escape(&spot, window, cx))
    }
}
