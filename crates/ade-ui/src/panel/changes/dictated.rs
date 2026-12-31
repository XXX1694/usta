use ade_core::SessionId;
use gpui_kit::{App, Context};

use super::Target;
use crate::panel::Panel;
use crate::voice::{Page, Stays, page_of_a_line, page_of_a_text, while_it_is};

impl Panel {
    fn is_written_for_another(
        said_for: Option<SessionId>,
        cx: &Context<Self>,
    ) -> impl Fn(&App) -> bool + use<> {
        let panel = cx.weak_entity();
        move |cx| {
            let written_for = panel.read_with(cx, |panel, _| panel.review.written_for);
            written_for.is_ok_and(|written_for| written_for != said_for)
        }
    }

    pub(super) fn page_of_the_message(&self, cx: &Context<Self>) -> Page {
        let said_for = self.review.written_for;
        let (reads, swaps) = (cx.weak_entity(), cx.weak_entity());
        let kept = Page::new(
            move |cx| {
                let session = said_for?;
                let kept = reads.read_with(cx, |panel, _| {
                    let kept = panel.review.drafts.get(&session);
                    kept.map(|kept| kept.message.clone()).unwrap_or_default()
                });
                kept.ok()
            },
            move |range, words, _, cx| {
                let swaps = swaps.update(cx, |panel, _| {
                    if let Some(session) = said_for {
                        let kept = panel.review.drafts.entry(session).or_default();
                        kept.message.replace_range(range, words);
                    }
                });
                swaps.ok();
            },
        );
        page_of_a_text(&self.review.message)
            .unless(Self::is_written_for_another(said_for, cx), kept)
    }

    pub(super) fn page_of_the_comment(&self, target: &Target, cx: &Context<Self>) -> Page {
        let session = target.session;
        let (reads, swaps) = (cx.weak_entity(), cx.weak_entity());
        let (read_at, swapped_at) = (target.clone(), target.clone());
        let kept = Page::new(
            move |cx| {
                let kept = reads.read_with(cx, |panel, _| {
                    let kept = panel.review.drafts.get(&session);
                    match kept.and_then(|kept| kept.comment.as_ref()) {
                        Some((place, _)) if *place != read_at => None,
                        Some((_, written)) => Some(written.clone()),
                        None => Some(String::new()),
                    }
                });
                kept.ok().flatten()
            },
            move |range, words, _, cx| {
                let swaps = swaps.update(cx, |panel, _| {
                    let kept = panel.review.drafts.entry(session).or_default();
                    let begun = || (swapped_at.clone(), String::new());
                    let (_, written) = kept.comment.get_or_insert_with(begun);
                    written.replace_range(range, words);
                });
                swaps.ok();
            },
        );
        page_of_a_line(&self.review.comment)
            .unless(Self::is_written_for_another(Some(session), cx), kept)
    }

    pub(super) fn the_comment_stays(&self, target: &Target, cx: &Context<Self>) -> Stays {
        let (target, panel) = (target.clone(), cx.weak_entity());
        while_it_is(move |cx| {
            let stays = panel.read_with(cx, |panel, _| {
                let is_here = panel.review.written_for == Some(target.session);
                !is_here || panel.review.target.as_ref() == Some(&target)
            });
            stays.unwrap_or(false)
        })
    }
}
