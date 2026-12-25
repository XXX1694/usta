use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Pixels, Window};

use crate::folio::measure;
use crate::ids;
use crate::panel::Panel;
use crate::theme::layout;

#[derive(Default)]
pub(super) struct Columns {
    split: bool,
    roomy: bool,
    before: Option<Pixels>,
}

impl Panel {
    pub fn shows_split(&self) -> bool {
        self.review.columns.split && self.review.columns.roomy
    }

    pub(in crate::panel) fn way_of_columns(&self, cx: &Context<Self>) -> Option<Button> {
        let split = self.shows_split();
        let (icon, hint) = match split {
            true => (IconName::Rows2, say::panel::one_column()),
            false => (IconName::Columns2, say::panel::side_by_side()),
        };
        let button = Button::new(ids::CHANGES_VIEW)
            .ghost()
            .icon(icon)
            .text_color(cx.theme().muted_foreground)
            .tooltip(hint)
            .on_click(cx.listener(move |this, _, _, cx| this.set_split(!split, cx)));
        self.can_split(cx).then_some(button)
    }

    pub(in crate::panel) fn can_split(&self, cx: &App) -> bool {
        let view = self.cockpit.read(cx);
        match view.panel_is_apart() {
            true => self.review.columns.roomy,
            false => view.widest_panel() >= measure::SPLIT,
        }
    }

    pub(in crate::panel) fn measure_columns(&mut self, window: &Window, cx: &App) {
        self.review.columns.roomy = self.width(window, cx) >= measure::SPLIT;
    }

    pub fn set_split(&mut self, split: bool, cx: &mut Context<Self>) {
        let columns = &mut self.review.columns;
        columns.split = split;
        if self.cockpit.read(cx).panel_is_apart() {
            return cx.notify();
        }
        let width = self.cockpit.read(cx).panel_width();
        let wanted = if split {
            columns.before = (width < measure::SPLIT).then_some(width);
            columns.before.map(|_| measure::SPLIT.px())
        } else {
            columns
                .before
                .take()
                .filter(|_| (width - measure::SPLIT).abs() < layout::HAIRLINE)
        };
        if let Some(wanted) = wanted {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.size_panel(wanted, cx));
        }
        cx.notify();
    }
}
