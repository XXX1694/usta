use ade_core::ProjectId;
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme, ResizableState, StyledExt, h_flex, resizable_panel, v_flex, v_resizable,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, Pixels, SharedString, TestSupportExt, Window, div,
};

use super::Sidebar;
use crate::commits::{Chronicle, Tree, distance};
use crate::focus::Keyboard as _;
use crate::segmented::{Segment, segmented};
use crate::tokens::{Type, commits as token, radius, size, space};
use crate::widgets::inline_icon;
use crate::{fill, ids};

const COMMITS: &str = "Commits";
const SESSIONS: &str = "Sessions";
const MORE: &str = "Show more";
const VARIANT: &str = "USTA_COMMITS";
const FIRST_FEW: usize = 12;
const MORE_AT_ONCE: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Switch,
    Floors,
    Unfolds,
}

pub(super) struct Commits {
    chronicle: Entity<Chronicle>,
    tree: Entity<Tree>,
    variant: Variant,
    shown: bool,
    most: usize,
    floors: Entity<ResizableState>,
}

impl Commits {
    pub(super) fn new(chronicle: Entity<Chronicle>, cx: &mut Context<Sidebar>) -> Self {
        let tree = cx.new(|cx| Tree::new(chronicle.clone(), cx));
        cx.observe(&tree, |_, _, cx| cx.notify()).detach();
        let variant = match std::env::var(VARIANT).as_deref() {
            Ok("b") => Variant::Floors,
            Ok("c") => Variant::Unfolds,
            _ => Variant::Switch,
        };
        Self {
            chronicle,
            tree,
            variant,
            shown: false,
            most: FIRST_FEW,
            floors: cx.new(|_| ResizableState::default()),
        }
    }
}

impl Sidebar {
    pub fn show_commits(&mut self, shown: bool, cx: &mut Context<Self>) {
        if self.commits.shown == shown {
            return;
        }
        self.commits.shown = shown;
        self.commits
            .chronicle
            .update(cx, |chronicle, cx| chronicle.set_looked_at(shown, cx));
        cx.notify();
    }

    pub fn focus_commits(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_commits(true, cx);
        self.commits
            .tree
            .update(cx, |tree, cx| tree.take_keyboard(window, cx));
    }

    fn tree_width(&self, cx: &App) -> Pixels {
        self.cockpit.read(cx).fit_widths().sidebar - space::S2 * 2.
    }

    fn whole_tree(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let width = self.tree_width(cx);
        self.commits
            .tree
            .update(cx, |tree, cx| tree.whole(width, window, cx))
    }

    fn project_name(&self, cx: &App) -> Option<SharedString> {
        let project = self.commits.chronicle.read(cx).project()?;
        let state = self.cockpit.read(cx).state();
        state
            .project(project)
            .map(|known| known.name.clone().into())
    }

    pub(super) fn with_commits(
        &mut self,
        list: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let middle = v_flex().flex_1().min_h_0().w_full();
        match self.commits.variant {
            Variant::Switch => {
                let shown = self.commits.shown;
                let body = if shown {
                    self.whole_tree(window, cx)
                } else {
                    list
                };
                middle
                    .child(self.switch(cx))
                    .child(div().flex_1().min_h_0().child(body))
            }
            Variant::Floors if self.commits.shown => {
                let tree = self.whole_tree(window, cx);
                let below = v_flex()
                    .size_full()
                    .child(self.floor_head(cx))
                    .child(div().flex_1().min_h_0().child(tree));
                middle.child(
                    v_resizable(ids::COMMITS_BORDER)
                        .with_state(&self.commits.floors)
                        .child(resizable_panel().child(div().size_full().child(list)))
                        .child(
                            resizable_panel()
                                .size(window.viewport_size().height * token::FLOOR)
                                .size_range(token::LEAST..Pixels::MAX)
                                .child(below),
                        ),
                )
            }
            Variant::Floors => middle.child(div().flex_1().min_h_0().child(list)).child(
                div()
                    .flex_none()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .child(self.floor_head(cx)),
            ),
            Variant::Unfolds => middle.child(div().flex_1().min_h_0().child(list)),
        }
    }

    fn switch(&self, cx: &Context<Self>) -> Div {
        let sidebar = cx.entity();
        let tabs = segmented(
            ids::COMMITS_TABS,
            [Segment::new(SESSIONS), Segment::new(COMMITS)],
            usize::from(self.commits.shown),
            move |at: &usize, _, cx| {
                sidebar.update(cx, |sidebar, cx| sidebar.show_commits(*at == 1, cx));
            },
            cx,
        );
        h_flex()
            .flex_none()
            .h(size::ROW_XL)
            .mt(space::S1)
            .px(space::S5)
            .gap(space::S2)
            .child(tabs)
            .child(div().flex_1())
            .when(self.commits.shown, |line| {
                line.children(distance(&self.commits.chronicle, cx))
            })
    }

    fn floor_head(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let shown = self.commits.shown;
        let chevron = if shown {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        };
        h_flex()
            .id(ids::COMMITS_FOLD)
            .flex_none()
            .h(size::ROW)
            .mx(space::S2)
            .px(space::S3)
            .gap(space::S1)
            .rounded(radius::MD)
            .cursor_pointer()
            .keyboard_stop(cx)
            .type_caption()
            .font_medium()
            .text_color(cx.theme().muted_foreground)
            .aria_expanded(shown)
            .child(COMMITS)
            .child(inline_icon(chevron).text_color(fill::idle(cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_right()
                    .font_normal()
                    .text_color(fill::idle(cx))
                    .children(self.project_name(cx)),
            )
            .children(distance(&self.commits.chronicle, cx))
            .on_click(cx.listener(|this, _, _, cx| {
                let shown = this.commits.shown;
                this.show_commits(!shown, cx);
            }))
            .test_support()
    }

    pub(super) fn commits_in(
        &mut self,
        project: ProjectId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let is_open = self.commits.chronicle.read(cx).project() == Some(project);
        if self.commits.variant != Variant::Unfolds || !is_open {
            return None;
        }
        let shown = self.commits.shown;
        let chevron = if shown {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        };
        let fold = quiet(ids::COMMITS_FOLD, cx)
            .aria_expanded(shown)
            .child(COMMITS)
            .child(inline_icon(chevron).text_color(fill::idle(cx)))
            .child(div().flex_1())
            .children(distance(&self.commits.chronicle, cx))
            .on_click(cx.listener(|this, _, _, cx| {
                let shown = this.commits.shown;
                this.show_commits(!shown, cx);
            }))
            .test_support();
        let (width, most) = (self.tree_width(cx), self.commits.most);
        let rows = shown.then(|| {
            let tree = self.commits.tree.clone();
            let grown = tree.update(cx, |tree, cx| tree.grown(width, Some(most), window, cx));
            grown.unwrap_or_else(|instead| instead)
        });
        let history = self.commits.chronicle.read(cx).history();
        let hides = shown && history.is_some_and(|history| history.len() > most);
        let more = hides.then(|| {
            quiet(ids::COMMITS_MORE, cx)
                .child(MORE)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.commits.most += MORE_AT_ONCE;
                    cx.notify();
                }))
                .test_support()
        });
        Some(
            v_flex()
                .w_full()
                .child(fold)
                .children(rows)
                .children(more)
                .into_any_element(),
        )
    }
}

fn quiet(id: &'static str, cx: &Context<Sidebar>) -> gpui_kit::Stateful<Div> {
    let hover = fill::hover(cx);
    h_flex()
        .id(id)
        .h(size::ROW_SM)
        .pl(space::S3 + size::ICON + space::S2)
        .pr(space::S3)
        .gap(space::S1)
        .rounded(radius::MD)
        .cursor_pointer()
        .keyboard_stop(cx)
        .hover(move |line| line.bg(hover))
        .type_caption()
        .text_color(cx.theme().muted_foreground)
}
