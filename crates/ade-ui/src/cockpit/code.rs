use ade_core::SessionId;
use gpui_kit::{Context, Pixels};

use super::{CenterView, Cockpit};
use crate::closed::Part;

impl Cockpit {
    pub fn code_width(&self) -> Pixels {
        let (fit, widths) = (self.fit(), self.fit_widths());
        let mut left = widths.window;
        if fit.sidebar {
            left -= widths.sidebar;
        }
        if fit.panel {
            left -= widths.panel;
        }
        left
    }

    pub fn hides_the_sidebar_for(&mut self, least: Pixels, cx: &mut Context<Self>) -> bool {
        if !self.sidebar_shown() {
            return false;
        }
        self.toggle_sidebar(cx);
        let has_room = self.code_width() >= least;
        if !has_room {
            self.toggle_sidebar(cx);
        }
        has_room
    }

    pub(super) fn may_have_the_chat_aside(&self) -> bool {
        self.view == CenterView::Code
            && !self.frame.panel_is_apart
            && self.selected_session().is_some()
    }

    pub(super) fn has_the_chat_aside(&self) -> bool {
        self.frame.chat_is_aside && self.may_have_the_chat_aside()
    }

    pub fn shows_the_chat_aside(&self) -> bool {
        self.has_the_chat_aside() && self.fit().panel
    }

    pub fn show_code(&mut self, cx: &mut Context<Self>) {
        if !Part::Code.is_open() {
            return;
        }
        self.turn_from_commit();
        if self.view != CenterView::Code {
            self.before_code = self.view;
            self.view = CenterView::Code;
            if self.before_code == CenterView::Session {
                self.puts_the_chat_aside();
            }
        }
        cx.notify();
    }

    fn puts_the_chat_aside(&mut self) {
        self.frame.hidden_before_the_code = Some(self.panel_collapsed);
        self.frame.chat_is_aside = true;
        if self.panel_collapsed && self.has_room_for_the_panel() {
            self.panel_collapsed = false;
        }
    }

    pub(super) fn takes_the_panel_back(&mut self) {
        if let Some(hidden) = self.frame.hidden_before_the_code.take() {
            self.panel_collapsed = hidden;
        }
    }

    pub fn leave_code(&mut self, cx: &mut Context<Self>) {
        if self.view == CenterView::Code {
            self.view = self.before_code;
            self.takes_the_panel_back();
            cx.notify();
        }
    }

    pub fn comes_to_the_chat(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if self.shown_session() == Some(session) {
            return;
        }
        let is_the_same = self.selected == Some(session) && self.may_have_the_chat_aside();
        if !is_the_same || !(self.fit().panel || self.has_room_for_the_panel()) {
            return self.open_session(session, cx);
        }
        self.frame.chat_is_aside = true;
        self.panel_collapsed = false;
        cx.notify();
    }

    pub fn toggle_code(&mut self, cx: &mut Context<Self>) {
        match self.view {
            CenterView::Code => self.leave_code(cx),
            _ => self.show_code(cx),
        }
    }
}
