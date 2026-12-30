use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use gpui_kit::component::input::{EditorState, RopeExt as _, Spacer, SpacerProvider};
use gpui_kit::{App, Context};

use super::Document;
use super::bringing::line_that_stays;

#[derive(Default)]
pub(super) struct Rooms(RefCell<Vec<Spacer>>);

impl SpacerProvider for Rooms {
    fn spacers(&self, lines: Range<usize>, _: &App) -> Vec<Spacer> {
        let all = self.0.borrow();
        let here = all.iter().filter(|room| lines.contains(&room.line()));
        here.cloned().collect()
    }
}

fn rows_above(line: usize, rooms: &[Spacer]) -> usize {
    let above = rooms.iter().filter(|room| match room.is_above() {
        true => room.line() <= line,
        false => room.line() < line,
    });
    above.map(Spacer::rows).sum()
}

impl Document {
    pub fn makes_room(&mut self, rooms: Vec<Spacer>, cx: &mut Context<Self>) {
        let is_new = *self.rooms.0.borrow() != rooms;
        let Some(field) = self.field().cloned().filter(|_| is_new) else {
            return;
        };
        let keeps_place = self.going.shows.is_none();
        let known = Rc::clone(&self.rooms);
        field.update(cx, |field: &mut EditorState, cx| {
            let stays = line_that_stays(field);
            let scrolled = field.scroll_y_f64();
            let rows = |line: usize| rows_above(line, &known.0.borrow()) as f64;
            let before = stays.map(rows);
            known.0.replace(rooms);
            if let (true, Some(before), Some(after), Some(height)) =
                (keeps_place, before, stays.map(rows), field.line_height())
                && (after - before).abs() > f64::EPSILON
            {
                let lower = (after - before) * f64::from(f32::from(height));
                field.set_scroll_y_f64((scrolled - lower).min(0.), cx);
            }
            field.set_spacer_provider(Some(known.clone()), cx);
        });
    }

    pub(super) fn site_span(&self, field: &EditorState, place: &Range<usize>) -> (usize, usize) {
        let text = field.text();
        let start_line = text.offset_to_point(place.start).row;
        let rooms = self.rooms.0.borrow();
        let rows_at = |line: usize, above: bool| -> usize {
            rooms
                .iter()
                .filter(|room| room.is_above() == above && room.line() == line)
                .map(Spacer::rows)
                .sum()
        };
        if place.is_empty() {
            if start_line == 0 {
                return (0, 1 + rows_at(0, true));
            }
            let anchor = start_line - 1;
            return (text.line_start_offset(anchor), 1 + rows_at(anchor, false));
        }
        let end_line = text
            .offset_to_point(place.end.saturating_sub(1).max(place.start))
            .row;
        let start_row = field.display_map().buffer_line_to_display_row(start_line);
        let end_row = field.display_map().buffer_line_to_display_row(end_line);
        let below: usize = rooms
            .iter()
            .filter(|room| !room.is_above() && room.line() >= start_line && room.line() <= end_line)
            .map(Spacer::rows)
            .sum();
        (place.start, end_row.saturating_sub(start_row) + 1 + below)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_counts_the_rooms_that_stand_over_it() {
        let rooms = [Spacer::above(0, 2), Spacer::below(3, 5)];
        for (line, wanted) in [(0, 2), (3, 2), (4, 7)] {
            assert_eq!(rows_above(line, &rooms), wanted, "line {line}");
        }
    }
}
