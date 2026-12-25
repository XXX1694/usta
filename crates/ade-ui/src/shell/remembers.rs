use gpui_kit::Context;

use super::Shell;
use crate::layout_memory;

impl Shell {
    pub(super) fn remember(&self, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let widths = view.fit_widths();
        let wished_panel = view.wished_panel();
        let sidebar_hidden = view.sidebar_hidden();
        let (panel_hidden, panel_waits) = view.panel_to_keep();
        let pinned = view.pinned().to_vec();
        let left_open = view.open_now();
        let beside = view.pair_to_keep();
        let stays_with = view.panel_is_apart().then(|| view.stay_to_keep());
        let sidebar = self.sidebar.read(cx);
        let folded = sidebar.folded();
        let (commits_hidden, commits_height) = (sidebar.commits_hidden(), sidebar.commits_height());
        layout_memory::change(cx, |kept| {
            kept.sidebar_width = Some(widths.sidebar.into());
            kept.panel_width = Some(wished_panel.into());
            kept.sidebar_hidden = sidebar_hidden;
            kept.panel_hidden = panel_hidden;
            kept.panel_waits = panel_waits;
            kept.pinned = pinned;
            kept.left_open = left_open;
            kept.beside = beside;
            if let Some(stays_with) = stays_with {
                kept.panel_stays_with = stays_with;
            }
            kept.folded = folded;
            kept.commits_hidden = commits_hidden;
            kept.commits_height = commits_height.map(f32::from);
        });
    }
}
