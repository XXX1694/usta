use std::collections::HashMap;
use std::mem::take;

use ade_core::SessionId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Pixels, Window};

use super::Panel;
use super::changes::Written;
use crate::cockpit::PanelTab;
use crate::column_head;
use crate::ids;
use crate::shortcuts::PanelApart;
use crate::tokens::{size, space};

pub(crate) struct Left {
    viewed: HashMap<(SessionId, String), u64>,
    written: Written,
}

impl Panel {
    pub(crate) fn hands_over(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Left {
        Left {
            viewed: take(&mut self.viewed),
            written: self.gives_what_is_written(window, cx),
        }
    }

    pub(crate) fn takes_over(&mut self, left: Left, window: &mut Window, cx: &mut Context<Self>) {
        self.viewed = left.viewed;
        self.takes_what_is_written(left.written, window, cx);
        cx.notify();
    }

    pub(super) fn seats_the_terminal(&self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let session = view
            .selected()
            .filter(|_| view.panel_tab() == PanelTab::Terminal);
        let active = session.and_then(|id| view.terminals().read(cx).active(id));
        if let Some(terminal) = active.map(|tab| tab.view.clone()) {
            terminal.update(cx, |terminal, cx| terminal.stands_in(window, cx));
        }
    }

    pub(super) fn width(&self, window: &Window, cx: &App) -> Pixels {
        let view = self.cockpit.read(cx);
        match view.panel_is_apart() {
            true => window.viewport_size().width,
            false => view.panel_width(),
        }
    }

    pub(super) fn room_for_tabs(&self, window: &Window, cx: &App) -> Pixels {
        let before = match self.cockpit.read(cx).panel_is_apart() {
            true => column_head::lights_room(window),
            false => space::S5,
        };
        self.width(window, cx) - before - size::ROW_SM - space::S3
    }

    pub(super) fn way_apart(&self, cx: &App) -> Button {
        let (icon, told) = match self.cockpit.read(cx).panel_is_apart() {
            true => (IconName::PanelRightOpen, say::columns::put_the_panel_back()),
            false => (IconName::AppWindow, say::columns::panel_in_a_window()),
        };
        Button::new(ids::PANEL_APART)
            .ghost()
            .text_color(cx.theme().muted_foreground)
            .icon(icon)
            .tooltip(told)
            .on_click(|_, window, cx| window.dispatch_action(Box::new(PanelApart), cx))
    }
}
