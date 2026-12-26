use gpui_kit::component::input::RopeExt as _;
use gpui_kit::{Context, Window};

use super::CodePage;
use crate::editor::desk::How;
use crate::editor::spot::{At, Spot};
use crate::editor::trail::Stop;

impl CodePage {
    fn stop_here(&self, cx: &Context<Self>) -> Option<Stop> {
        let front = self.front()?.read(cx);
        let field = front.field()?.read(cx);
        let place = field.text().offset_to_point(field.cursor());
        Some(Stop {
            path: front.path().to_owned(),
            line: place.row + 1,
            byte: place.column,
        })
    }

    pub(super) fn leaves_a_trail(&mut self, cx: &Context<Self>) {
        if let Some(here) = self.stop_here(cx) {
            self.trail.leaves(here);
        }
    }

    pub fn walks_the_trail(&mut self, is_back: bool, window: &mut Window, cx: &mut Context<Self>) {
        let here = self.stop_here(cx);
        let stop = match is_back {
            true => self.trail.goes_back(here),
            false => self.trail.goes_ahead(here),
        };
        let Some(Stop { path, line, byte }) = stop else {
            return;
        };
        self.puts_in_front(&path, How::Preview, window, cx);
        if let Some(front) = self.front().cloned() {
            let spot = Spot {
                line,
                at: At::Bytes(byte..byte),
            };
            front.update(cx, |document, cx| document.goes_to_a_spot(spot, cx));
        }
        self.takes_the_keyboard(window, cx);
        self.remembers_soon(cx);
        cx.notify();
    }
}
