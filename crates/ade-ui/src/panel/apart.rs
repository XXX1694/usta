use std::collections::HashMap;
use std::mem::take;

use ade_core::{SessionId, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Pixels, SharedString, TestSupportExt, Window, div};

use super::Panel;
use super::changes::Written;
use crate::cockpit::PanelTab;
use crate::column_head;
use crate::ids;
use crate::segmented::{Segment, fits_at_its_shortest};
use crate::shortcuts::PanelApart;
use crate::tokens::{Type, size, space};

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
            .panel_session()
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
        let (before, buttons) = match self.cockpit.read(cx).panel_is_apart() {
            true => (column_head::lights_room(window), 2.),
            false => (space::S5, 1.),
        };
        self.width(window, cx) - before - size::ROW_SM * buttons - space::S3
    }

    pub(super) fn room_beside_the_way_apart(
        &self,
        tabs: &[Segment],
        window: &Window,
        cx: &App,
    ) -> (Pixels, bool) {
        let room = self.room_for_tabs(window, cx);
        let has_a_way =
            self.cockpit.read(cx).panel_is_apart() || fits_at_its_shortest(tabs, room, window, cx);
        match has_a_way {
            true => (room, true),
            false => (room + size::ROW_SM, false),
        }
    }

    pub(super) fn whose_it_is(&self, session: &TaskSession, cx: &App) -> Option<Div> {
        let view = self.cockpit.read(cx);
        let stays = view.panel_stays_with().is_some();
        let (icon, told) = match stays {
            true => (IconName::PinOff, say::columns::follow_the_active_session()),
            false => (IconName::Pin, say::columns::stay_with_this_session()),
        };
        let (cockpit, id) = (self.cockpit.clone(), session.id);
        let stay = Button::new(ids::PANEL_STAYS)
            .ghost()
            .text_color(cx.theme().muted_foreground)
            .icon(icon)
            .tooltip(told)
            .on_click(move |_, _, cx| {
                let kept = (!stays).then_some(id);
                cockpit.update(cx, |cockpit, cx| cockpit.keep_the_panel_with(kept, cx));
            });
        let title = SharedString::from(session.shown_title().to_owned());
        let name = div()
            .id(ids::PANEL_OF)
            .min_w_0()
            .truncate()
            .type_caption()
            .text_color(cx.theme().muted_foreground)
            .aria_label(title.clone())
            .child(title)
            .test_support();
        let row = h_flex().flex_1().min_w_0().justify_end().gap(space::S1);
        view.panel_is_apart().then(|| row.child(name).child(stay))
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
