use gpui_kit::{Context, EventEmitter};

use super::Cockpit;

pub struct PanelWanted;

impl EventEmitter<PanelWanted> for Cockpit {}

impl Cockpit {
    pub fn panel_is_apart(&self) -> bool {
        self.frame.panel_is_apart
    }

    pub fn panel_stands_apart(&mut self, apart: bool, cx: &mut Context<Self>) {
        self.frame.panel_is_apart = apart;
        self.panel_collapsed = false;
        self.terminal_maximized = false;
        cx.notify();
    }

    pub(super) fn calls_the_panel(&self, cx: &mut Context<Self>) -> bool {
        if self.frame.panel_is_apart {
            cx.emit(PanelWanted);
        }
        self.frame.panel_is_apart
    }
}
