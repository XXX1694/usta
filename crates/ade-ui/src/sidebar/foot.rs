use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Pixels, TestSupportExt, Window};

use super::Sidebar;
use super::nav::nav_row;
use crate::closed::Part;
use crate::cockpit::{CenterView, PanelTab};
use crate::ids;
use crate::look::ActiveLook as _;
use crate::tokens::{size, space};

fn rows() -> f32 {
    match Part::Code.is_open() {
        true => 3.,
        false => 2.,
    }
}

pub(super) fn tall() -> Pixels {
    (size::ROW * rows()).px() + space::S2 * 2.
}

impl Sidebar {
    fn leads_to(
        &self,
        (id, icon, tab): (&'static str, IconName, PanelTab),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let view = self.cockpit.read(cx);
        let is_shown = view.panel_tab() == tab && view.panel_shown();
        let opener = self.cockpit.clone();
        nav_row(id, icon, tab.label(), is_shown, window, cx)
            .on_click(move |_, _, cx| {
                opener.update(cx, |cockpit, cx| {
                    cockpit.close_projects(cx);
                    cockpit.show_panel(tab, cx);
                });
            })
            .test_support()
            .into_any_element()
    }

    pub(super) fn foot(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let is_open = self.cockpit.read(cx).view() == CenterView::Settings;
        let opener = self.cockpit.clone();
        let commits = (
            ids::PROJECTS_COMMITS,
            IconName::GitBranch,
            PanelTab::Commits,
        );
        let commits = self.leads_to(commits, window, cx);
        let files = Part::Code.is_open().then(|| {
            let files = (ids::PROJECTS_FILES, IconName::Folder, PanelTab::Files);
            self.leads_to(files, window, cx)
        });
        let settings = nav_row(
            ids::SIDEBAR_SETTINGS,
            IconName::Settings,
            say::settings::settings(),
            is_open,
            window,
            cx,
        )
        .on_click(move |_, _, cx| {
            opener.update(cx, |cockpit, cx| {
                cockpit.close_projects(cx);
                cockpit.show_settings(cx);
            });
        })
        .test_support();
        v_flex()
            .id(ids::SIDEBAR_FOOT)
            .flex_none()
            .p(space::S2)
            .border_t_1()
            .border_color(cx.look().glass.hair)
            .child(commits)
            .children(files)
            .child(settings)
            .into_any_element()
    }
}
