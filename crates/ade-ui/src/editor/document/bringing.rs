use ade_files::Spans;
use gpui_kit::component::input::{EditorState, RopeExt as _};
use gpui_kit::{App, Context, Entity, Window};

use super::folds::{is_hidden, opens_around};

const HALF: f64 = 0.5;
const OVER_THE_TEXT: f64 = 8.;
pub(super) const A_THIRD: f64 = 1. / 3.;

struct Stays {
    place: usize,
    from_the_top: f64,
}

fn height_of_a_line(field: &EditorState) -> Option<f64> {
    let height = f64::from(f32::from(field.line_height()?));
    (height > 0.).then_some(height)
}

fn row_of(field: &EditorState, place: usize) -> f64 {
    let line = field.text().offset_to_point(place).row;
    let row = field.display_map().buffer_line_to_display_row(line);
    row as f64
}

fn place_that_stays(field: &EditorState, height: f64) -> usize {
    let scrolled = -field.scroll_y_f64();
    let seen = f64::from(f32::from(field.input_bounds().size.height));
    let top = row_of(field, field.cursor()) * height - scrolled;
    if top >= 0. && top + height <= seen {
        return field.cursor();
    }
    let first = (scrolled / height).ceil() as usize;
    let line = field.display_map().display_row_to_buffer_line(first);
    field.text().line_start_offset(line)
}

pub(super) fn line_that_stays(field: &EditorState) -> Option<usize> {
    let place = place_that_stays(field, height_of_a_line(field)?);
    Some(field.text().offset_to_point(place).row)
}

impl Stays {
    fn of(field: &EditorState) -> Option<Self> {
        let height = height_of_a_line(field)?;
        let place = place_that_stays(field, height);
        Some(Self {
            place,
            from_the_top: row_of(field, place) * height + field.scroll_y_f64(),
        })
    }

    fn stays(&self, edits: &Spans, field: &mut EditorState, cx: &mut Context<EditorState>) {
        let Some(height) = height_of_a_line(field) else {
            return;
        };
        let row = row_of(field, edits.carry(self.place));
        let scrolled = row * height - self.from_the_top;
        field.set_scroll_y_f64(-scrolled.max(0.), cx);
    }
}

pub(super) fn bring(field: &Entity<EditorState>, edits: &Spans, window: &mut Window, cx: &mut App) {
    field.update(cx, |field, cx| {
        let Some(whole) = edits.whole(&field.text().to_string()) else {
            return;
        };
        let stays = Stays::of(field);
        let selections = field.selections();
        field.set_selected_range(whole.old, cx);
        field.replace(whole.new, window, cx);
        let carried = selections.into_iter().map(|(range, is_reversed)| {
            let carried = edits.carry(range.start)..edits.carry(range.end);
            (carried, is_reversed)
        });
        field.set_selections(carried.collect(), cx);
        if let Some(stays) = stays {
            stays.stays(edits, field, cx);
        }
    });
}

pub(super) fn is_seen(field: &EditorState, place: usize) -> bool {
    if is_hidden(field, place) {
        return false;
    }
    let Some(height) = height_of_a_line(field) else {
        return false;
    };
    let seen = f64::from(f32::from(field.input_bounds().size.height));
    let top = row_of(field, place) * height + field.scroll_y_f64();
    top >= height && top + height * 2. <= seen
}

fn whole_lines(scrolled: f64, least: f64, height: f64) -> f64 {
    let stands = |lines: f64| match lines > 0. {
        true => lines * height + OVER_THE_TEXT,
        false => 0.,
    };
    let higher = stands((scrolled / height).floor());
    match higher >= least {
        true => higher,
        false => stands((scrolled / height).ceil()),
    }
}

pub(super) fn shows(field: &Entity<EditorState>, place: usize, cx: &mut App) {
    shows_below(field, place, HALF, cx);
}

pub(super) fn shows_below(field: &Entity<EditorState>, place: usize, part: f64, cx: &mut App) {
    field.update(cx, |field, cx| {
        let Some(height) = height_of_a_line(field) else {
            return;
        };
        opens_around(field, place, cx);
        let seen = f64::from(f32::from(field.input_bounds().size.height));
        let middle = row_of(field, place) * height - (seen - height) * part;
        field.set_scroll_y_f64(-whole_lines(middle, 0., height), cx);
    });
}

pub(super) fn shows_site(
    field: &Entity<EditorState>,
    place: usize,
    rows: usize,
    part: f64,
    cx: &mut App,
) {
    field.update(cx, |field, cx| {
        let Some(height) = height_of_a_line(field) else {
            return;
        };
        opens_around(field, place, cx);
        let seen = f64::from(f32::from(field.input_bounds().size.height));
        let wanted = (seen - height) * part;
        let fits = (seen - rows as f64 * height).max(0.);
        let row = row_of(field, place) * height;
        let scrolled = whole_lines(row - wanted.min(fits), row - fits, height);
        field.set_scroll_y_f64(-scrolled, cx);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_line_in_sight_is_whole() {
        let of = |scrolled, least| whole_lines(scrolled, least, 20.);
        assert_eq!(of(-30., -90.), 0.);
        assert_eq!(of(12., 0.), 0., "half a line is not worth the way");
        assert_eq!(of(50., 0.), 2. * 20. + OVER_THE_TEXT);
        assert_eq!(of(59., 55.), 3. * 20. + OVER_THE_TEXT, "the end stays in");
    }
}
