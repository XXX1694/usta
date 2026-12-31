use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, IntoElement, Pixels, StyleRefinement, Window, div};

use crate::cockpit::{Cockpit, PanelTab};
use crate::panel::Panel;

#[derive(IntoElement)]
struct Kept<V: Render> {
    view: Entity<V>,
    is_drawn_anew: bool,
}

impl<V: Render> RenderOnce for Kept<V> {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        if window.is_a11y_active() {
            return div().size_full().child(self.view).into_any_element();
        }
        if self.is_drawn_anew {
            return self.view.into_any_element();
        }
        let whole = StyleRefinement::default().size_full();
        self.view.cached(whole).into_any_element()
    }
}

pub(crate) fn kept<V: Render>(view: &Entity<V>) -> AnyElement {
    let (view, is_drawn_anew) = (view.clone(), false);
    Kept {
        view,
        is_drawn_anew,
    }
    .into_any_element()
}

fn drawn_anew<V: Render>(view: &Entity<V>) -> AnyElement {
    let (view, is_drawn_anew) = (view.clone(), true);
    Kept {
        view,
        is_drawn_anew,
    }
    .into_any_element()
}

pub(crate) fn still<V: Render>(
    view: Entity<V>,
    height: Pixels,
    is_the_same: bool,
    window: &Window,
) -> AnyElement {
    if !is_the_same || window.is_a11y_active() {
        return view.into_any_element();
    }
    let place = StyleRefinement::default().w_full().h(height);
    view.cached(place).into_any_element()
}

pub(crate) fn side_panel(panel: &Entity<Panel>, cockpit: &Entity<Cockpit>, cx: &App) -> AnyElement {
    match cockpit.read(cx).panel_tab() {
        PanelTab::Changes
        | PanelTab::Team
        | PanelTab::Chat
        | PanelTab::Commits
        | PanelTab::Files => kept(panel),
        PanelTab::Preview | PanelTab::Terminal => drawn_anew(panel),
    }
}
