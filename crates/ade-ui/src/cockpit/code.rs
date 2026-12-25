use gpui_kit::Context;

use super::{CenterView, Cockpit};
use crate::closed::Part;

impl Cockpit {
    pub fn show_code(&mut self, cx: &mut Context<Self>) {
        if !Part::Code.is_open() {
            return;
        }
        self.turn_from_commit();
        if self.view != CenterView::Code {
            self.before_code = self.view;
            self.view = CenterView::Code;
        }
        cx.notify();
    }

    pub fn leave_code(&mut self, cx: &mut Context<Self>) {
        if self.view == CenterView::Code {
            self.view = self.before_code;
            cx.notify();
        }
    }

    pub fn toggle_code(&mut self, cx: &mut Context<Self>) {
        match self.view {
            CenterView::Code => self.leave_code(cx),
            _ => self.show_code(cx),
        }
    }
}
