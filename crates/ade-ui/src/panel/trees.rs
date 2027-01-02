use std::rc::Rc;

use ade_core::SessionId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, SharedString, TestSupportExt, Window, div};

use super::{Panel, turn};
use crate::cockpit::{Cockpit, PanelTab};
use crate::column_head::{self, Rule};
use crate::commits::{Chronicle, Tree, distance};
use crate::files::Files;
use crate::segmented::{Segment, segmented_within};
use crate::tokens::{Type, size, space};
use crate::{fill, ids};

#[derive(Clone)]
pub struct Trees {
    chronicle: Entity<Chronicle>,
    tree: Entity<Tree>,
    files: Entity<Files>,
}

impl Trees {
    pub fn new(chronicle: Entity<Chronicle>, cx: &mut App) -> Self {
        let tree = cx.new(|cx| Tree::new(chronicle.clone(), cx));
        let files = cx.new(|cx| Files::new(chronicle.clone(), cx));
        Self {
            chronicle,
            tree,
            files,
        }
    }

    pub fn files(&self) -> &Entity<Files> {
        &self.files
    }

    pub fn commits(&self) -> &Entity<Tree> {
        &self.tree
    }

    pub fn are_looked_at(&self, cockpit: &Entity<Cockpit>, cx: &mut App) {
        let view = cockpit.read(cx);
        let shown = view.panel_shown().then(|| view.panel_tab());
        self.chronicle.update(cx, |chronicle, cx| {
            chronicle.set_looked_at(shown == Some(PanelTab::Commits), cx);
        });
        self.files.update(cx, |files, cx| {
            files.is_looked_at(shown == Some(PanelTab::Files), cx);
        });
    }

    pub fn show(
        &self,
        tab: PanelTab,
        cockpit: &Entity<Cockpit>,
        window: &mut Window,
        cx: &mut App,
    ) {
        cockpit.update(cx, |cockpit, cx| cockpit.show_panel(tab, cx));
        if !cockpit.read(cx).panel_is_apart() {
            self.take_the_keyboard(tab, window, cx);
        }
    }

    fn take_the_keyboard(&self, tab: PanelTab, window: &mut Window, cx: &mut App) {
        match tab {
            PanelTab::Files => self
                .files
                .update(cx, |files, cx| files.take_keyboard(window, cx)),
            _ => self
                .tree
                .update(cx, |tree, cx| tree.take_keyboard(window, cx)),
        }
    }

    pub fn point_at(&self, session: Option<SessionId>, cockpit: &Entity<Cockpit>, cx: &mut App) {
        let state = cockpit.read(cx).state();
        let session = session.and_then(|id| state.session(id));
        let folder = session.map(|session| session.project_root.clone());
        self.tree.update(cx, |tree, cx| tree.point_at(folder, cx));
    }

    fn project_name(&self, cockpit: &Entity<Cockpit>, cx: &App) -> Option<SharedString> {
        let project = self.chronicle.read(cx).project()?;
        let state = cockpit.read(cx).state();
        state
            .project(project)
            .map(|known| known.name.clone().into())
    }
}

impl Panel {
    pub(super) fn of_the_project(
        &mut self,
        tab: PanelTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let width = self.width(window, cx) - space::S2 * 2.;
        let tree = match tab {
            PanelTab::Files => {
                let files = self.trees.files.clone();
                files.update(cx, |files, cx| files.whole(window, cx))
            }
            _ => {
                let tree = self.trees.tree.clone();
                tree.update(cx, |tree, cx| tree.whole(width, window, cx))
            }
        };
        let id = match tab {
            PanelTab::Files => ids::FLOOR_FILES,
            _ => ids::FLOOR_COMMITS,
        };
        v_flex()
            .id(id)
            .size_full()
            .child(self.whose_trees(tab, cx))
            .child(div().flex_1().min_h_0().child(tree))
            .test_support()
            .into_any_element()
    }

    pub(super) fn alone_with_the_project(
        &mut self,
        tab: PanelTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let all: Rc<[PanelTab]> = self.cockpit.read(cx).panel_tabs(cx).collect();
        let selected = all.iter().position(|known| *known == tab);
        let selected = selected.unwrap_or_default();
        let comes = self.comes(tab, selected, window, cx);
        let (tabs, pick) = (self.cockpit.clone(), Rc::clone(&all));
        let head = segmented_within(
            self.room_for_tabs(window, cx),
            ids::PANEL_TABS,
            all.iter().map(|tab| Segment::new(tab.label())),
            selected,
            move |index: &usize, window, cx| {
                if let Some(tab) = pick.get(*index).copied() {
                    tabs.update(cx, |cockpit, cx| cockpit.pick_panel(tab, window, cx));
                }
            },
            (&*window, &**cx),
        );
        let row = match self.cockpit.read(cx).panel_is_apart() {
            true => h_flex().pl(column_head::lights_room(window)),
            false => h_flex().pl(space::S5),
        };
        let row = row
            .pr(space::S3)
            .child(head)
            .child(div().flex_1())
            .child(self.way_apart(cx));
        let body = self.of_the_project(tab, window, cx);
        let page = div().id(ids::PANEL_BODY).flex_1().min_h_0().child(body);
        v_flex()
            .size_full()
            .child(column_head::column_head(
                ids::PANEL_HEAD,
                Rule::Open,
                row,
                cx,
            ))
            .child(turn::coming(page, comes).test_support())
            .into_any_element()
    }

    pub(super) fn whose_trees(&self, tab: PanelTab, cx: &Context<Self>) -> AnyElement {
        let name = self.trees.project_name(&self.cockpit, cx);
        let name = div()
            .id(ids::PANEL_PROJECT)
            .flex_1()
            .min_w_0()
            .truncate()
            .type_caption()
            .text_color(fill::idle(cx))
            .children(name)
            .test_support();
        let tells_the_distance = tab != PanelTab::Commits;
        let can_add = tab == PanelTab::Files && !self.trees.files.read(cx).is_gone();
        let add = can_add.then(|| {
            let files = self.trees.files.clone();
            Button::new(ids::FILES_ADD)
                .ghost()
                .xsmall()
                .icon(IconName::Plus)
                .text_color(cx.theme().muted_foreground)
                .tooltip(say::code::new_file())
                .on_click(move |_, window, cx| {
                    files.update(cx, |files, cx| files.names_a_new_here(false, window, cx));
                })
        });
        h_flex()
            .flex_none()
            .h(size::ROW_SM)
            .px(space::S5)
            .gap(space::S2)
            .child(name)
            .children(
                tells_the_distance
                    .then(|| distance(&self.trees.chronicle, cx))
                    .flatten(),
            )
            .children(add)
            .into_any_element()
    }
}
