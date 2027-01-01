use std::ops::Range;
use std::sync::Arc;

use ade_files::Spans;
use ade_lsp::{Mistake, Weight};
use gpui_kit::component::highlighter::{Diagnostic, DiagnosticSeverity};
use gpui_kit::component::input::{EditorState, Rope, RopeExt as _};
use gpui_kit::{AppContext as _, Context, Task};

use super::Document;
use super::contest::PAUSE;
use crate::editor::gutter::seen_rows;

#[derive(Default)]
pub(super) struct Mistakes {
    all: Vec<Mistake>,
    carrying: Option<Task<()>>,
    laying: Option<Task<()>>,
}

pub(super) fn carried(place: &Range<usize>, old: &Range<usize>, now: usize) -> Range<usize> {
    let carry = |at: usize| match at {
        at if at >= old.end => at - old.end + now,
        at if at > old.start => old.start,
        at => at,
    };
    let (start, end) = (carry(place.start), carry(place.end));
    start..end.max(start)
}

fn not_grown(place: &Range<usize>, old: &Range<usize>, now: usize) -> Range<usize> {
    let is_put_in_behind_it = old.is_empty() && old.start == place.end && !place.is_empty();
    match is_put_in_behind_it {
        true => place.clone(),
        false => carried(place, old, now),
    }
}

impl Mistakes {
    pub(super) fn follow(&mut self, old: Range<usize>, now: usize) {
        for mistake in &mut self.all {
            mistake.place = not_grown(&mistake.place, &old, now);
        }
    }
}

fn severity(weight: Weight) -> DiagnosticSeverity {
    match weight {
        Weight::Error => DiagnosticSeverity::Error,
        Weight::Warning => DiagnosticSeverity::Warning,
        Weight::Note => DiagnosticSeverity::Info,
        Weight::Hint => DiagnosticSeverity::Hint,
    }
}

fn mark_of(mistake: &Mistake, text: &Rope) -> Diagnostic {
    let at = |offset: usize| text.offset_to_position(offset.min(text.len()));
    let place = at(mistake.place.start)..at(mistake.place.end);
    Diagnostic::new(place, mistake.words.clone()).with_severity(severity(mistake.weight))
}

fn near_the_screen(field: &EditorState) -> Option<Range<usize>> {
    let screen = field.visible_row_range()?.len();
    let seen = seen_rows(field);
    let text = field.text();
    let last = text.lines_len().saturating_sub(1);
    let first = seen.start.min(seen.end).saturating_sub(screen).min(last);
    let end = (seen.start.max(seen.end) + screen).min(last);
    Some(text.line_start_offset(first)..text.line_end_offset(end))
}

impl Document {
    pub fn mistakes(&self) -> &[Mistake] {
        &self.mistakes.all
    }

    pub fn count_of(&self, weight: Weight) -> usize {
        let all = self.mistakes.all.iter();
        all.filter(|mistake| mistake.weight == weight).count()
    }

    pub fn has_mistakes(&mut self, of: Arc<str>, all: Vec<Mistake>, cx: &mut Context<Self>) {
        let Some(field) = self.field() else {
            return;
        };
        let now = field.read(cx).text().clone();
        if now == *of {
            self.mistakes.carrying = None;
            return self.takes_the_mistakes(all, cx);
        }
        let asked = now.clone();
        let carried = cx.background_spawn(async move {
            let edits = Spans::between(&of, &now.to_string());
            let mut all = all;
            for mistake in &mut all {
                mistake.place = edits.carry_range(&mistake.place);
            }
            all
        });
        self.mistakes.carrying = Some(cx.spawn(async move |this, cx| {
            let all = carried.await;
            this.update(cx, |this, cx| {
                let text = this.field().map(|field| field.read(cx).text());
                if text == Some(&asked) {
                    this.takes_the_mistakes(all, cx);
                }
            })
            .ok();
        }));
    }

    fn takes_the_mistakes(&mut self, all: Vec<Mistake>, cx: &mut Context<Self>) {
        self.mistakes.all = all;
        self.lays_the_mistakes(cx);
        cx.notify();
    }

    pub fn forgets_the_mistakes(&mut self, cx: &mut Context<Self>) {
        self.mistakes.carrying = None;
        if !self.mistakes.all.is_empty() {
            self.takes_the_mistakes(Vec::new(), cx);
        }
    }

    pub(super) fn lays_the_mistakes(&mut self, cx: &mut Context<Self>) {
        let Some(field) = self.field().cloned() else {
            return;
        };
        self.mistakes
            .all
            .sort_by_key(|mistake| (mistake.place.start, mistake.place.end));
        let near = near_the_screen(field.read(cx));
        let is_near = |mistake: &&Mistake| {
            let place = &mistake.place;
            near.as_ref()
                .is_none_or(|near| place.start <= near.end && place.end >= near.start)
        };
        let near: Vec<&Mistake> = self.mistakes.all.iter().filter(is_near).collect();
        let are_some_far = near.len() < self.mistakes.all.len();
        field.update(cx, |field, cx| {
            let text = field.text().clone();
            if let Some(shown) = field.diagnostics_mut() {
                shown.reset(&text);
                shown.extend(near.into_iter().map(|mistake| mark_of(mistake, &text)));
            }
            cx.notify();
        });
        self.mistakes.laying = are_some_far.then(|| Self::lays_the_far_ones(cx));
    }

    fn lays_the_far_ones(cx: &Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            let begun = this.update(cx, |this, cx| {
                let field = this.field()?.read(cx);
                let mut shown = field.diagnostics()?.clone();
                let (text, all) = (field.text().clone(), this.mistakes.all.clone());
                let laid = cx.background_spawn(async move {
                    shown.reset(&text);
                    shown.extend(all.iter().map(|mistake| mark_of(mistake, &text)));
                    shown
                });
                Some((this.turn, laid))
            });
            let Ok(Some((turn, laid))) = begun else {
                return;
            };
            let laid = laid.await;
            this.update(cx, |this, cx| {
                let Some(field) = this.field().filter(|_| this.turn == turn).cloned() else {
                    return;
                };
                field.update(cx, |field, cx| {
                    if let Some(shown) = field.diagnostics_mut() {
                        *shown = laid;
                    }
                    cx.notify();
                });
            })
            .ok();
        })
    }

    pub fn mistake_on(&self, line: Range<usize>) -> Option<&Mistake> {
        let here = self.mistakes.all.iter();
        let here = here.filter(|it| it.place.start <= line.end && it.place.end >= line.start);
        here.min_by_key(|mistake| (mistake.weight, mistake.place.start))
    }

    pub(super) fn goes_to_a_mistake(&mut self, by: isize, cx: &mut Context<Self>) {
        let Some(field) = self.field() else {
            return;
        };
        let cursor = field.read(cx).cursor();
        let mut places: Vec<usize> = self
            .mistakes
            .all
            .iter()
            .filter(|mistake| mistake.weight <= Weight::Warning)
            .map(|mistake| mistake.place.start)
            .collect();
        places.dedup();
        let next = match by < 0 {
            true => places.iter().rev().find(|place| **place < cursor),
            false => places.iter().find(|place| **place > cursor),
        };
        let around = if by < 0 {
            places.last()
        } else {
            places.first()
        };
        if let Some(place) = next.or(around).copied() {
            self.goes_to(&(place..place), cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mistake_goes_with_the_text_around_it() {
        assert_eq!(carried(&(10..14), &(2..2), 5), 13..17, "typed before it");
        assert_eq!(carried(&(10..14), &(20..21), 20), 10..14, "after it");
        assert_eq!(carried(&(10..14), &(11..12), 11), 10..13, "inside of it");
        assert_eq!(carried(&(10..14), &(8..16), 9), 8..8, "with it");
    }

    #[test]
    fn a_mistake_does_not_grow_by_what_is_typed_at_its_ends() {
        assert_eq!(not_grown(&(10..14), &(14..14), 15), 10..14, "behind it");
        assert_eq!(not_grown(&(10..14), &(10..10), 11), 11..15, "before it");
        assert_eq!(not_grown(&(10..14), &(12..12), 13), 10..15, "inside of it");
        assert_eq!(not_grown(&(10..14), &(12..14), 15), 10..15, "its end anew");
        assert_eq!(not_grown(&(10..10), &(10..10), 11), 11..11, "an empty one");
        assert_eq!(carried(&(10..14), &(14..14), 15), 10..15, "a stop does");
    }
}
