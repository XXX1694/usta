use std::ops::Range;

use ade_files::Spans;
use gpui_kit::component::input::Rope;
use gpui_kit::{Context, Window};

use super::{Document, bringing};
use crate::editor::lines::{self, Changed, Way};
use crate::editor::{remark, same};
use crate::syntax::Lang;

type Chosen = Vec<Range<usize>>;

impl Document {
    fn chosen(&self, cx: &Context<Self>) -> Option<(Rope, Chosen)> {
        let field = self.field()?.read(cx);
        let chosen = field.selections().into_iter().map(|(range, _)| range);
        Some((field.text().clone(), chosen.collect()))
    }

    fn shapes(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        shape: impl FnOnce(&Rope, &[Range<usize>]) -> Changed,
    ) {
        let is_composing = self
            .field()
            .is_some_and(|field| field.read(cx).is_composing());
        let Some((text, chosen)) = self.chosen(cx).filter(|_| !is_composing) else {
            return;
        };
        if self.is_only_read() {
            return;
        }
        let Changed { edits, selections } = shape(&text, &chosen);
        let Ok(edits) = Spans::new(edits, &text.to_string()) else {
            return;
        };
        if edits.is_empty() {
            return;
        }
        self.brings(&edits, window, cx);
        self.chooses(selections, cx);
    }

    pub(super) fn chooses(&self, selections: Chosen, cx: &mut Context<Self>) {
        let Some(field) = self.field() else {
            return;
        };
        field.update(cx, |field, cx| match selections.as_slice() {
            [] => {}
            [only] => field.set_selected_range(only.clone(), cx),
            _ => {
                let all = selections.into_iter().map(|range| (range, false));
                field.set_selections(all.collect(), cx);
            }
        });
    }

    pub fn replaces(&mut self, edits: &Spans, window: &mut Window, cx: &mut Context<Self>) {
        if !edits.is_empty() && !self.is_only_read() {
            self.brings(edits, window, cx);
            self.changed(cx);
        }
    }

    pub fn shows_a_place(&mut self, place: &Range<usize>, cx: &mut Context<Self>) {
        let Some(field) = self.field().cloned() else {
            return;
        };
        if !bringing::is_seen(field.read(cx), place.start) {
            bringing::shows(&field, place.start, cx);
        }
    }

    pub fn moves_lines(&mut self, way: Way, window: &mut Window, cx: &mut Context<Self>) {
        self.shapes(window, cx, |text, chosen| lines::moved(text, chosen, way));
    }

    pub fn doubles_lines(&mut self, way: Way, window: &mut Window, cx: &mut Context<Self>) {
        self.shapes(window, cx, |text, chosen| lines::doubled(text, chosen, way));
    }

    pub fn removes_lines(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.shapes(window, cx, lines::removed);
    }

    pub fn remarks(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(lang) = Lang::of_path(&self.path().to_string_lossy()) else {
            return;
        };
        self.shapes(window, cx, |text, chosen| {
            let edits = remark::remarked(text, chosen, lang);
            let carried = Spans::new(edits.clone(), &text.to_string()).unwrap_or_default();
            let carry = |range: &Range<usize>| carried.carry(range.start)..carried.carry(range.end);
            Changed {
                selections: chosen.iter().map(carry).collect(),
                edits,
            }
        });
    }

    pub fn chooses_the_next_same(&mut self, cx: &mut Context<Self>) {
        let (Some((text, chosen)), Some(field)) = (self.chosen(cx), self.field()) else {
            return;
        };
        let Some(last) = chosen.last() else {
            return;
        };
        if last.is_empty() {
            let words = chosen
                .iter()
                .map(|place| same::word_at(&text, place.start).unwrap_or_else(|| place.clone()));
            return self.chooses(words.collect(), cx);
        }
        if let Some(next) = same::next(&text, &chosen) {
            field.update(cx, |field, cx| field.add_selection(next, cx));
        }
    }

    pub fn chooses_every_same(&mut self, cx: &mut Context<Self>) {
        let Some((text, chosen)) = self.chosen(cx) else {
            return;
        };
        let place = chosen
            .last()
            .cloned()
            .and_then(|last| match last.is_empty() {
                true => same::word_at(&text, last.start),
                false => Some(last),
            });
        if let Some(place) = place {
            self.chooses(same::every(&text, &place), cx);
        }
    }
}
