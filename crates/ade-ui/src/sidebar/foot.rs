use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, Window, div};

use super::Sidebar;
use super::nav::nav_row;
use crate::cockpit::CenterView;
use crate::tokens::{Type, size, space};
use crate::{bar, ids, release};

impl Sidebar {
    fn missed(&self, cx: &App) -> Option<usize> {
        let missed = usize::try_from(self.cockpit.read(cx).skipped_events());
        Some(missed.unwrap_or(usize::MAX)).filter(|missed| *missed > 0)
    }

    pub(super) fn has_a_foot(&self, cx: &App) -> bool {
        !bar::is_shown(self.cockpit.read(cx), cx) || self.missed(cx).is_some()
    }

    pub(super) fn foot(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.has_a_foot(cx) {
            return None;
        }
        let view = self.cockpit.read(cx);
        let (is_open, has_a_bar) = (view.view() == CenterView::Settings, bar::is_shown(view, cx));
        let missed = self.missed(cx).map(|missed| {
            div()
                .id(ids::TITLE_MISSED)
                .px(space::S3)
                .type_caption()
                .text_color(cx.theme().muted_foreground)
                .child(SharedString::from(say::sidebar::missed(missed)))
                .test_support()
        });
        let settings = (!has_a_bar).then(|| {
            let newer = release::offered(&self.cockpit, cx);
            let newer = newer.and_then(|_| release::sign(size::ICON.px(), cx));
            let opener = self.cockpit.clone();
            nav_row(
                ids::SIDEBAR_SETTINGS,
                IconName::Settings,
                say::settings::settings(),
                is_open,
                window,
                cx,
            )
            .children(newer)
            .on_click(move |_, _, cx| {
                opener.update(cx, |cockpit, cx| cockpit.show_settings(cx));
            })
            .test_support()
        });
        let foot = v_flex()
            .id(ids::SIDEBAR_FOOT)
            .flex_none()
            .p(space::S2)
            .gap(space::S1)
            .children(missed)
            .children(settings);
        Some(foot.into_any_element())
    }
}
