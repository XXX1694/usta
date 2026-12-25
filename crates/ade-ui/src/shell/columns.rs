use gpui_kit::{App, Context, Pixels, Window};

use super::Shell;
use crate::theme::layout;

const SIDEBAR_COLUMN: usize = 0;
const PANEL_COLUMN: usize = 2;

impl Shell {
    pub(super) fn columns_changed(&mut self, cx: &mut Context<Self>) {
        let sizes = self.columns.read(cx).sizes().clone();
        let measured =
            |ix: usize, least: Pixels| sizes.get(ix).copied().filter(|size| *size >= least);
        let widths = self.cockpit.read(cx).fit_widths();
        let sidebar =
            measured(SIDEBAR_COLUMN, layout::SIDEBAR_RANGE.start).unwrap_or(widths.sidebar);
        let widest = self.widest_panel(cx);
        let panel = measured(PANEL_COLUMN, layout::panel_range().start)
            .filter(|panel| *panel < widest || widths.panel < widest)
            .unwrap_or(widths.panel);
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.set_column_widths(sidebar, panel, cx)
        });
        self.remember(cx);
    }

    pub(super) fn widest_panel(&self, cx: &App) -> Pixels {
        let view = self.cockpit.read(cx);
        if view.sidebar_shown() && !view.fit().beside {
            layout::panel_range().end
        } else {
            view.widest_panel()
        }
    }

    pub(super) fn size_revealed_panel(
        &mut self,
        widest: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let wanted = match self.panel_sized_for {
            None => self.kept_widths.1,
            Some(_) => self.cockpit.read(cx).fit_widths().panel,
        };
        let width = wanted.min(widest);
        if self.panel_sized_for == Some(width) || self.columns.read(cx).is_resizing() {
            return;
        }
        self.panel_sized_for = Some(width);
        self.size_column(PANEL_COLUMN, width, window, cx);
    }

    pub(super) fn size_revealed_sidebar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::replace(&mut self.sidebar_was_seen, true) {
            self.size_column(SIDEBAR_COLUMN, self.kept_widths.0, window, cx);
        }
    }

    fn size_column(
        &self,
        column: usize,
        width: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let columns = self.columns.clone();
        window.defer(cx, move |window, cx| {
            columns.update(cx, |columns, cx| {
                columns.resize_panel(column, width, window, cx);
            });
        });
    }
}
