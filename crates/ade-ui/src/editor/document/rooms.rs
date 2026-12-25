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
        let known = Rc::clone(&self.rooms);
        field.update(cx, |field: &mut EditorState, cx| {
            let stays = line_that_stays(field);
            let scrolled = field.scroll_y_f64();
            let rows = |line: usize| rows_above(line, &known.0.borrow()) as f64;
            let before = stays.map(rows);
            known.0.replace(rooms);
            if let (Some(before), Some(after), Some(height)) =
                (before, stays.map(rows), field.line_height())
            {
                let lower = (after - before) * f64::from(f32::from(height));
                field.set_scroll_y_f64((scrolled - lower).min(0.), cx);
            }
            field.set_spacer_provider(Some(known.clone()), cx);
        });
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
