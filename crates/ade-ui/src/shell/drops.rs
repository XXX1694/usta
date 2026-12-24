use gpui_kit::component::WindowExt as _;
use gpui_kit::{Context, DragMoveEvent, ExternalPaths, Pixels, Window};

use super::Shell;
use crate::cockpit::{CenterView, PanelTab};

impl Shell {
    pub(super) fn takes_files(&self, cx: &Context<Self>) -> bool {
        let view = self.cockpit.read(cx);
        let reads = view.commit_read().is_some() && !view.fit().panel;
        view.view() == CenterView::Session && view.selected_session().is_some() && !reads
    }

    fn is_over_a_terminal(&self, x: Pixels, window: &Window, cx: &Context<Self>) -> bool {
        let view = self.cockpit.read(cx);
        if view.terminal_maximized() {
            return true;
        }
        let edge = window.viewport_size().width - view.fit_widths().panel;
        view.fit().panel && view.panel_tab() == PanelTab::Terminal && x > edge
    }

    pub(super) fn carried_over(
        &mut self,
        moved: &DragMoveEvent<ExternalPaths>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let paths = moved.drag(cx).paths().to_vec();
        let is_ours = self.takes_files(cx)
            && !window.has_active_dialog(cx)
            && !self.is_over_a_terminal(moved.event.position.x, window, cx);
        self.session.update(cx, |session, cx| {
            session.carry_over(is_ours.then_some(&paths), cx);
        });
    }

    pub(super) fn carried_away(&mut self, cx: &mut Context<Self>) {
        self.session
            .update(cx, |session, cx| session.carry_over(None, cx));
    }

    pub(super) fn dropped(
        &mut self,
        dropped: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.takes_files(cx) {
            self.session
                .update(cx, |session, cx| session.drop_files(dropped, window, cx));
        }
    }
}
