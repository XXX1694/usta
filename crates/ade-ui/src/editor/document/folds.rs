use gpui_kit::Context;
use gpui_kit::component::input::{EditorState, FoldRange, RopeExt as _};

use super::Document;

fn hides(fold: &FoldRange, row: usize) -> bool {
    fold.start_line < row && row < fold.end_line
}

fn is_folded(folded: &[FoldRange], fold: &FoldRange) -> bool {
    folded.iter().any(|it| it.start_line == fold.start_line)
}

fn to_fold(all: &[FoldRange], folded: &[FoldRange], row: usize) -> Option<usize> {
    let around = all
        .iter()
        .filter(|fold| fold.start_line <= row && row < fold.end_line)
        .filter(|fold| !is_folded(folded, fold));
    around.map(|fold| fold.start_line).max()
}

fn to_open(folded: &[FoldRange], row: usize) -> Option<usize> {
    let around = folded
        .iter()
        .filter(|fold| fold.start_line <= row && row <= fold.end_line);
    around.map(|fold| fold.start_line).max()
}

fn row_of_the_cursor(field: &EditorState) -> usize {
    field.text().offset_to_point(field.cursor()).row
}

fn stands_at_the_end_of(field: &mut EditorState, row: usize, cx: &mut Context<EditorState>) {
    let end = field.text().line_end_offset(row);
    field.set_selected_range(end..end, cx);
}

pub(super) fn is_hidden(field: &EditorState, place: usize) -> bool {
    let row = field.text().offset_to_point(place).row;
    let mut folded = field.display_map().folded_ranges().iter();
    folded.any(|fold| hides(fold, row))
}

pub(super) fn opens_around(field: &mut EditorState, place: usize, cx: &mut Context<EditorState>) {
    if is_hidden(field, place) {
        let at = field.text().offset_to_position(place);
        field.unfold_at(at, cx);
    }
}

impl Document {
    pub fn folds_here(&mut self, cx: &mut Context<Self>) {
        let Some(field) = self.field().cloned() else {
            return;
        };
        field.update(cx, |field, cx| {
            let row = row_of_the_cursor(field);
            let folded = field.display_map().folded_ranges();
            let Some(start) = to_fold(field.fold_candidates(), folded, row) else {
                return;
            };
            if row > start {
                stands_at_the_end_of(field, start, cx);
            }
            field.set_folded(start, true, cx);
        });
    }

    pub fn opens_here(&mut self, cx: &mut Context<Self>) {
        let Some(field) = self.field().cloned() else {
            return;
        };
        field.update(cx, |field, cx| {
            let row = row_of_the_cursor(field);
            if let Some(start) = to_open(field.display_map().folded_ranges(), row) {
                field.set_folded(start, false, cx);
            }
        });
    }

    pub fn folds_everything(&mut self, cx: &mut Context<Self>) {
        let Some(field) = self.field().cloned() else {
            return;
        };
        field.update(cx, |field, cx| {
            let row = row_of_the_cursor(field);
            let all = field.fold_candidates().iter();
            let around = all.filter(|fold| hides(fold, row));
            if let Some(start) = around.map(|fold| fold.start_line).min() {
                stands_at_the_end_of(field, start, cx);
            }
            field.fold_all(cx);
        });
    }

    pub fn opens_everything(&mut self, cx: &mut Context<Self>) {
        if let Some(field) = self.field() {
            field.update(cx, |field, cx| field.unfold_all(cx));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_fold_around_the_cursor_is_taken() {
        let fold = |(start, end)| FoldRange::new(start, end);
        let all = [(0, 9), (2, 6), (3, 5)].map(fold);
        for (row, folded, wanted) in [
            (4, &[][..], Some(3)),
            (4, &[(3, 5)][..], Some(2)),
            (5, &[][..], Some(2)),
            (2, &[][..], Some(2)),
            (8, &[][..], Some(0)),
            (9, &[][..], None),
            (0, &[(0, 9)][..], None),
        ] {
            let folded: Vec<FoldRange> = folded.iter().copied().map(fold).collect();
            assert_eq!(to_fold(&all, &folded, row), wanted, "{row}, {folded:?}");
        }
        let folded = [(0, 9), (2, 6)].map(fold);
        assert_eq!(to_open(&folded, 2), Some(2));
        assert_eq!(to_open(&folded, 0), Some(0));
        assert_eq!(to_open(&folded, 10), None);
    }
}
