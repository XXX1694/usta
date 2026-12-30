use gpui_kit::component::{h_resizable, resizable_panel};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Pixels, div};

use super::Shell;
use super::slide::{Moving, Slides};
use crate::cockpit::Fit;
use crate::ids;
use crate::kept::{kept, side_panel};
use crate::look::Material;
use crate::theme::layout;
use crate::tokens::island::{self, Around, Place};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lies {
    pub(super) left: Around,
    pub(super) middle: Around,
    pub(super) right: Around,
}

impl Lies {
    pub(super) fn of(fit: Fit, window: Pixels, has_a_foot: bool) -> Self {
        let middle = Place::Middle {
            alone_left: !fit.sidebar,
            alone_right: !fit.panel,
        };
        Self {
            left: island::around(Place::Left, window, has_a_foot),
            middle: island::around(middle, window, has_a_foot),
            right: island::around(Place::Right, window, has_a_foot),
        }
    }

    pub(super) fn spare(window: Pixels) -> Pixels {
        island::EDGE - island::gap(window) / 2.
    }
}

impl Shell {
    pub(super) fn islands(
        &self,
        lies: Lies,
        moving: &[Moving; 2],
        (fit, reads, widest): (Fit, bool, Pixels),
        (center, is_bare): (impl IntoElement, bool),
        cx: &Context<Self>,
    ) -> Div {
        let [aside, beside] = moving;
        let panel = match reads {
            true => kept(&self.reader),
            false => side_panel(&self.panel, &self.cockpit, cx),
        };
        let sidebar = (lies.left, Material::Chrome);
        let columns = h_resizable(ids::SHELL_COLUMNS)
            .with_state(&self.columns)
            .with_handle_appearance(Slides::dividers())
            .child(
                resizable_panel()
                    .size(self.kept_widths.0)
                    .size_range(layout::SIDEBAR_RANGE)
                    .fixed()
                    .visible(fit.sidebar)
                    .child(aside.over(ids::ISLAND_SIDEBAR, sidebar, kept(&self.sidebar), cx)),
            )
            .child(resizable_panel().child(Slides::between(
                ids::ISLAND_CENTRE,
                moving,
                (lies.middle, (!is_bare).then_some(Material::Pane)),
                center,
                cx,
            )))
            .child(
                resizable_panel()
                    .size(self.kept_widths.1)
                    .size_range(layout::panel_range().start..widest)
                    .fixed()
                    .visible(fit.panel)
                    .child(beside.over(ids::ISLAND_PANEL, (lies.right, Material::Pane), panel, cx)),
            );
        div().flex_1().min_h_0().child(columns)
    }
}
