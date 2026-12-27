use std::ops::Range;
use std::time::Duration;

use ade_files::{Overwritten, Span, Spans};
use gpui_kit::component::input::InputEditsEvent;
use gpui_kit::{Context, Window};

use super::bringing::{A_THIRD, bring, shows_site};
use super::contest::{Kind, Lost, carried};
use super::{Brought, Document};
use crate::editor::settle::{Site, Typed};
use crate::motion::now;

const QUIET: Duration = Duration::from_millis(400);
const LOOKS_EVERY: Duration = Duration::from_millis(100);

fn one_after_another(mut spans: Vec<Span>) -> Vec<Span> {
    spans.sort_by_key(|span| (span.old.start, span.old.end));
    let mut apart: Vec<Span> = Vec::new();
    for span in spans {
        let met = apart.last_mut();
        let met =
            met.filter(|last| span.old.start < last.old.end || span.old.start == last.old.start);
        match met {
            Some(last) => {
                last.old.end = last.old.end.max(span.old.end);
                last.new.push_str(&span.new);
            }
            None => apart.push(span),
        }
    }
    apart
}

impl Document {
    pub fn sites(&self) -> Option<(Kind, &[Site])> {
        self.contest.shown()
    }

    pub fn waits_for_a_choice(&self) -> bool {
        self.contest.is_waiting()
    }

    pub fn is_quiet(&self) -> bool {
        self.contest.waits_for_quiet.is_none()
    }

    pub(super) fn waits_for_quiet(&mut self, cx: &mut Context<Self>) {
        let until = |this: &Self| this.contest.typed_at.map(|typed| typed + QUIET);
        if until(self).is_none_or(|until| until <= now(cx)) {
            return;
        }
        self.contest.waits_for_quiet = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(LOOKS_EVERY).await;
                let is_over = this.update(cx, |this, cx| {
                    let is_over = until(this).is_none_or(|until| until <= now(cx));
                    if is_over {
                        this.contest.waits_for_quiet = None;
                        cx.notify();
                    }
                    is_over
                });
                if is_over.unwrap_or(true) {
                    return;
                }
            }
        }));
    }

    pub fn site_at_the_cursor(&self, cursor: usize) -> Option<usize> {
        let (_, sites) = self.sites()?;
        sites.iter().position(|site| site.holds(cursor))
    }

    pub(super) fn brings(&mut self, edits: &Spans, window: &mut Window, cx: &mut Context<Self>) {
        let Some(field) = self.field().cloned() else {
            return;
        };
        bring(&field, edits, window, cx);
        let text = field.read(cx).text().clone();
        self.contest.carries(edits, text);
        cx.emit(Brought(edits.clone()));
    }

    pub(super) fn hears_the_edits(&mut self, event: &InputEditsEvent, cx: &mut Context<Self>) {
        self.turn += 1;
        for (edit, _) in event.edits() {
            let old = edit.start_byte..edit.old_end_byte;
            self.stops.follow(&old, edit.new_end_byte);
            self.mistakes.follow(old, edit.new_end_byte);
        }
        let text = self.field().map(|field| field.read(cx).text());
        let has_no_places = self.contest.sites_mut().next().is_none();
        if has_no_places || self.contest.stands_for.as_ref() == text {
            return;
        }
        for (edit, after) in event.edits() {
            let typed = Typed {
                from: edit.start_byte,
                to: edit.old_end_byte,
                now: edit.new_end_byte,
                length_before: after.len() + edit.old_end_byte - edit.new_end_byte,
            };
            self.contest.sites_mut().for_each(|site| site.moves(typed));
            self.contest.stands_for = Some(after.clone());
        }
    }

    pub(super) fn loses(&mut self, over: Overwritten, now: &str, cx: &mut Context<Self>) {
        let Some(field) = self.field() else {
            return;
        };
        let known = field.read(cx).text().clone();
        let text = known.to_string();
        let is_as_before = over.places.iter().any(|place| place.is_as_before);
        let sites = over.places.into_iter().map(|place| Site {
            place: place.now,
            other: place.mine.into(),
            there: 0..0,
            is_touched: false,
            is_unfolded: false,
        });
        self.contest.lost = Some(Lost {
            sites: carried(sites.collect(), now, &text),
            is_as_before,
            is_shown: is_as_before,
        });
        self.contest.stands_for = Some(known);
        self.contest.at = 0;
        self.waits_for_quiet(cx);
    }

    pub fn puts_back(&mut self, at: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(lost), Some(field)) = (&self.contest.lost, self.field().cloned()) else {
            return;
        };
        let chosen = lost.sites.iter().enumerate();
        let chosen = chosen.filter(|(place, _)| at.is_none_or(|at| at == *place));
        let spans = chosen.map(|(_, site)| Span {
            old: site.place.clone(),
            new: site.other.to_string(),
        });
        let text = field.read(cx).text().to_string();
        if let Ok(edits) = Spans::new(one_after_another(spans.collect()), &text) {
            self.leaves(at, cx);
            self.brings(&edits, window, cx);
        }
    }

    pub fn leaves(&mut self, at: Option<usize>, cx: &mut Context<Self>) {
        let left = self.contest.lost.take().and_then(|mut lost| {
            lost.sites = match at {
                Some(at) => {
                    let others = lost.sites.into_iter().enumerate();
                    let others = others.filter(|(place, _)| *place != at);
                    others.map(|(_, site)| site).collect()
                }
                None => Vec::new(),
            };
            (!lost.sites.is_empty()).then_some(lost)
        });
        self.contest.lost = left;
        cx.notify();
    }

    pub fn shows_what_was_rewritten(&mut self, cx: &mut Context<Self>) {
        if let Some(lost) = &mut self.contest.lost {
            lost.is_shown = true;
        }
        self.goes_to_a_site(0, cx);
    }

    pub fn goes_to_a_site(&mut self, by: isize, cx: &mut Context<Self>) {
        let Some((_, sites)) = self.sites() else {
            return self.goes_to_a_mistake(by, cx);
        };
        let count = sites.len().cast_signed();
        let at = (self.contest.at.cast_signed() + by).rem_euclid(count.max(1));
        let Some(place) = sites.get(at.cast_unsigned()).map(|site| site.place.clone()) else {
            return;
        };
        self.contest.at = at.cast_unsigned();
        self.goes_to(&place, cx);
        cx.notify();
    }

    pub(super) fn goes_to(&self, place: &Range<usize>, cx: &mut Context<Self>) {
        let Some(field) = self.field().cloned() else {
            return;
        };
        field.update(cx, |field, cx| {
            field.set_selected_range(place.start..place.start, cx);
        });
        let (anchor, rows) = self.site_span(field.read(cx), place);
        shows_site(&field, anchor, rows, A_THIRD, cx);
    }

    pub fn unfolds(&mut self, at: usize, cx: &mut Context<Self>) {
        if let Some(site) = self.contest.sites_mut().nth(at) {
            site.is_unfolded = true;
            cx.notify();
        }
    }

    pub fn site_place(&self, at: usize) -> Option<Range<usize>> {
        let (_, sites) = self.sites()?;
        Some(sites.get(at)?.place.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_that_grew_together_are_put_back_one_after_another() {
        let span = |old: Range<usize>, new: &str| Span {
            old,
            new: new.to_owned(),
        };
        let spans = vec![span(4..9, "b\n"), span(0..6, "a\n"), span(12..13, "c\n")];
        let apart = one_after_another(spans);
        assert_eq!(apart, [span(0..9, "a\nb\n"), span(12..13, "c\n")]);
        assert!(Spans::new(apart, "0123456789abcdef").is_ok());
        let same = one_after_another(vec![span(3..3, "x"), span(3..3, "y")]);
        assert_eq!(same, [span(3..3, "xy")]);
    }
}
