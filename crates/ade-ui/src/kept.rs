use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, StyleRefinement};

use crate::cockpit::{Cockpit, PanelTab};
use crate::panel::Panel;

pub(crate) fn kept<V: Render>(view: &Entity<V>) -> AnyElement {
    let whole = StyleRefinement::default().size_full();
    view.clone().cached(whole).into_any_element()
}

pub(crate) fn side_panel(panel: &Entity<Panel>, cockpit: &Entity<Cockpit>, cx: &App) -> AnyElement {
    match cockpit.read(cx).panel_tab() {
        PanelTab::Changes | PanelTab::Team => kept(panel),
        PanelTab::Preview | PanelTab::Terminal | PanelTab::Chat => panel.clone().into_any_element(),
    }
}
