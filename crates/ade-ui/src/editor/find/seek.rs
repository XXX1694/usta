use std::ops::Range;
use std::path::Path;
use std::time::Duration;

use ade_files::search::{Ask, AskError, Search};
use ade_files::{Span, Spans};
use gpui_kit::component::input::{EditorState, RangeDecoration, RangeDecorationStyle, Rope};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Window};

use super::{Finding, Lights};
use crate::editor::page::CodePage;
use crate::fill;

fn places_in(ask: &Ask, text: &Rope) -> Result<Vec<Range<usize>>, AskError> {
    match Search::new(Path::new(""), ask) {
        Ok(search) => Ok(search.places(&text.to_string())),
        Err(AskError::Nothing) => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

fn first_from(places: &[Range<usize>], from: usize) -> Option<usize> {
    let after = places.iter().position(|place| place.start >= from);
    after.or((!places.is_empty()).then_some(0))
}

impl Finding {
    fn lights_up(&mut self, field: &Entity<EditorState>, cx: &mut App) {
        let lights = self.lights.get_or_insert_with(|| {
            let mut new = || {
                field.update(cx, |field, cx| {
                    field.create_range_decorations_collection(Vec::new(), cx)
                })
            };
            Lights {
                others: new(),
                here: new(),
            }
        });
        let (quiet, bright) = (fill::found(cx), fill::found_here(cx));
        let light = |place: &Range<usize>, ink| {
            RangeDecoration::new(place.clone())
                .with_style(RangeDecorationStyle::Fill)
                .with_color(ink)
        };
        let here = self.at;
        let others = self.places.iter().enumerate();
        let others = others.filter(|(at, _)| Some(*at) != here);
        let others = others.map(|(_, place)| light(place, quiet));
        lights.others.set(others.collect(), cx);
        let here = here.and_then(|at| self.places.get(at));
        let here = here.map(|place| light(place, bright));
        lights.here.set(here.into_iter().collect(), cx);
    }
}

impl CodePage {
    fn field_to_find_in(&self, cx: &App) -> Option<Entity<EditorState>> {
        let (finding, front) = (self.finding.as_ref()?, self.front()?.read(cx));
        let field = front.field().filter(|_| front.path() == finding.of);
        field.cloned()
    }

    pub(super) fn seeks(&mut self, pause: Duration, goes_there: bool, cx: &mut Context<Self>) {
        let Some(field) = self.field_to_find_in(cx) else {
            return;
        };
        let Some(finding) = &mut self.finding else {
            return;
        };
        let ask = finding.ask(cx);
        finding.seeking = Some(cx.spawn(async move |page, cx| {
            if !pause.is_zero() {
                cx.background_executor().timer(pause).await;
            }
            let text = page.read_with(cx, |_, cx| field.read(cx).text().clone());
            let Ok(text) = text else {
                return;
            };
            let found = cx.background_spawn(async move {
                let found = places_in(&ask, &text);
                (found, text)
            });
            let (found, text) = found.await;
            page.update(cx, |page, cx| {
                page.has_sought(found, text, goes_there, cx);
            })
            .ok();
        }));
    }

    fn has_sought(
        &mut self,
        found: Result<Vec<Range<usize>>, AskError>,
        text: Rope,
        goes_there: bool,
        cx: &mut Context<Self>,
    ) {
        let field = self.field_to_find_in(cx);
        let (Some(field), Some(finding)) = (field, &mut self.finding) else {
            return;
        };
        let is_old = *field.read(cx).text() != text;
        finding.seeking = None;
        finding.is_broken = found.is_err();
        finding.places = found.unwrap_or_default();
        let from = finding.from;
        finding.at = first_from(&finding.places, from);
        finding.text = text;
        if is_old {
            return self.seeks(super::AFTER_AN_EDIT, goes_there, cx);
        }
        finding.lights_up(&field, cx);
        if goes_there {
            self.shows_the_found_place(cx);
        }
        cx.notify();
    }

    fn shows_the_found_place(&mut self, cx: &mut Context<Self>) {
        let place = self.finding.as_ref().and_then(Finding::place).cloned();
        if let (Some(place), Some(front)) = (place, self.front().cloned()) {
            front.update(cx, |document, cx| document.shows_a_place(&place, cx));
        }
    }

    pub fn goes_to_a_found_place(&mut self, by: isize, cx: &mut Context<Self>) {
        let field = self.field_to_find_in(cx);
        let (Some(field), Some(finding)) = (field, &mut self.finding) else {
            return;
        };
        let count = finding.places.len().cast_signed();
        let Some(at) = finding.at.filter(|_| count > 0) else {
            return;
        };
        let at = (at.cast_signed() + by).rem_euclid(count).cast_unsigned();
        finding.at = Some(at);
        finding.from = finding.places[at].start;
        finding.lights_up(&field, cx);
        self.shows_the_found_place(cx);
        cx.notify();
    }

    fn puts(&mut self, all: bool, window: &mut Window, cx: &mut Context<Self>) {
        let field = self.field_to_find_in(cx);
        let (Some(field), Some(front), Some(finding)) =
            (field, self.front().cloned(), &self.finding)
        else {
            return;
        };
        if front.read(cx).is_only_read() || *field.read(cx).text() != finding.text {
            return;
        }
        let text = finding.text.to_string();
        let with = finding.instead.read(cx).value().to_string();
        let Ok(search) = Search::new(Path::new(""), &finding.ask(cx)) else {
            return;
        };
        let chosen: Vec<Range<usize>> = match all {
            true => finding.places.clone(),
            false => finding.place().into_iter().cloned().collect(),
        };
        let spans = chosen.iter().map(|place| Span {
            old: place.clone(),
            new: search.instead(&text, place, &with),
        });
        let Ok(edits) = Spans::new(spans.collect(), &text) else {
            return;
        };
        let next = chosen.last().map_or(0, |place| edits.carry(place.end));
        if let Some(finding) = &mut self.finding {
            finding.from = if all { finding.from } else { next };
        }
        front.update(cx, |document, cx| document.replaces(&edits, window, cx));
        self.seeks(Duration::ZERO, true, cx);
    }

    pub fn puts_instead(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.puts(false, window, cx);
    }

    pub fn puts_instead_of_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.puts(true, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_place_is_the_one_after_the_cursor_or_the_top_one() {
        let places = [2..4, 8..10, 20..22];
        assert_eq!(first_from(&places, 5), Some(1));
        assert_eq!(first_from(&places, 8), Some(1));
        assert_eq!(first_from(&places, 21), Some(0), "from the top again");
        assert_eq!(first_from(&[], 0), None);
    }
}
