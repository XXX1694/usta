use gpui_kit::{App, Pixels, Window};

use super::super::SessionView;
use crate::tokens::space;

pub(super) struct Opened {
    ix: usize,
    has_rested: bool,
}

impl Opened {
    pub(super) fn at(ix: usize) -> Self {
        Self {
            ix,
            has_rested: false,
        }
    }
}

fn goes_up_by(below: Pixels, above: Pixels) -> Pixels {
    below.min(above).max(Pixels::ZERO)
}

impl SessionView {
    pub(in super::super) fn stand_while_rows_open(&mut self, window: &Window, cx: &App) {
        if self.folds.moving(cx) || self.crews_move(cx) {
            self.list.pause_following_tail();
        }
        self.keep_the_opened_in_sight(window, cx);
    }

    fn keep_the_opened_in_sight(&mut self, window: &Window, cx: &App) {
        let Some(mut opened) = self.crews.opened.take() else {
            return;
        };
        if self.crew_lead(opened.ix, cx) != Some(opened.ix) {
            return;
        }
        if let Some(at) = self.list.bounds_for_item(opened.ix) {
            let seen = self.list.viewport_bounds();
            let below = at.bottom() + space::S3 - seen.bottom();
            self.list
                .scroll_by(goes_up_by(below, at.top() - seen.top()));
        }
        let is_over = opened.has_rested;
        opened.has_rested = !self.crews_move(cx);
        if !is_over {
            window.request_animation_frame();
            self.crews.opened = Some(opened);
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    #[test]
    fn the_chat_goes_up_until_the_list_ends_in_sight_or_its_head_is_on_top() {
        for (below, above, goes) in [
            (-40., 200., 0.),
            (90., 200., 90.),
            (400., 200., 200.),
            (90., -10., 0.),
        ] {
            assert_eq!(goes_up_by(px(below), px(above)), px(goes));
        }
    }
}
