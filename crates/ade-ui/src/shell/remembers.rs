use gpui_kit::Context;

use super::Shell;
use crate::layout_memory;

impl Shell {
    pub(super) fn remember(&self, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let wished_panel = view.wished_panel();
        let (panel_hidden, panel_waits) = view.panel_to_keep();
        let panel_tab = view.panel_tab().kept();
        let pinned = view.pinned().to_vec();
        let left_open = view.open_now();
        let beside = view.pair_to_keep();
        let stays_with = view.panel_is_apart().then(|| view.stay_to_keep());
        let sidebar = self.sidebar.read(cx);
        let folded = sidebar.folded();
        layout_memory::change(cx, |kept| {
            kept.panel_width = Some(wished_panel.into());
            kept.panel_hidden = panel_hidden;
            kept.panel_waits = panel_waits;
            kept.panel_tab = panel_tab;
            kept.pinned = pinned;
            kept.left_open = left_open;
            kept.beside = beside;
            if let Some(stays_with) = stays_with {
                kept.panel_stays_with = stays_with;
            }
            kept.folded = folded;
        });
    }
}
