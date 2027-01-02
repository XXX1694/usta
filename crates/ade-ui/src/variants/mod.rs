mod acts;
pub(crate) mod bar;
mod cells;
mod diff;
mod grid;
mod head;
mod rows;
pub(crate) mod strip;
pub(crate) mod words;

use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{Folder, VariantGroup, VariantGroupId, VariantPicture};
use ade_git::FileDiff;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, Entity, FocusHandle, KeyDownEvent, Role, ScrollHandle, Subscription, Task,
    TestSupportExt, Window, div,
};

use self::grid::Grid;
use crate::cockpit::{CenterView, Cockpit, name_of};
use crate::home::center_width;
use crate::pinned::{Passed, pinned};
use crate::session::shelf::open_large;
use crate::tokens::space;
use crate::{ids, page};

pub(crate) use acts::asks_to_take_none;
pub(crate) use head::head;

pub(super) enum Difference {
    Looks,
    Is(Vec<FileDiff>),
    CannotBeRead,
}

pub(super) struct Pair {
    pub(super) of: (u8, u8),
    pub(super) difference: Difference,
    _reads: Task<()>,
}

pub(super) struct Taking {
    pub(super) no: u8,
    pub(super) known: Arc<VariantGroup>,
}

impl Taking {
    fn has_failed(&self, group: &Arc<VariantGroup>) -> bool {
        let own = group.variant(self.no);
        let is_stuck = own.is_some_and(|it| matches!(it.folder, Folder::NotBack(_)));
        is_stuck && !Arc::ptr_eq(&self.known, group)
    }
}

pub struct VariantsPage {
    pub(super) cockpit: Entity<Cockpit>,
    pub(super) at: Option<u8>,
    pub(super) taking: Option<Taking>,
    pub(super) pair: Option<Pair>,
    shown: Option<VariantGroupId>,
    pub(super) scroll: ScrollHandle,
    pub(super) names: Passed,
    focus: FocusHandle,
    _follows: Subscription,
}

impl VariantsPage {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let follows = cx.observe_in(&cockpit, window, |this, _, window, cx| {
            this.follow(window, cx);
            cx.notify();
        });
        Self {
            cockpit,
            at: None,
            taking: None,
            pair: None,
            shown: None,
            scroll: ScrollHandle::new(),
            names: Passed::default(),
            focus: cx.focus_handle(),
            _follows: follows,
        }
    }

    pub fn taking(&self) -> Option<u8> {
        self.taking.as_ref().map(|taking| taking.no)
    }

    pub(super) fn group(&self, cx: &gpui_kit::App) -> Option<Arc<VariantGroup>> {
        let view = self.cockpit.read(cx);
        let CenterView::Variants(id) = view.view() else {
            return None;
        };
        view.state().ways().group(id).cloned()
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let CenterView::Variants(id) = self.cockpit.read(cx).view() else {
            self.shown = None;
            return;
        };
        let Some(group) = self.group(cx) else {
            self.cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
            return;
        };
        if self.shown != Some(id) {
            (self.shown, self.at) = (Some(id), None);
            (self.taking, self.pair) = (None, None);
            self.scroll.set_offset(Default::default());
            self.focus.focus(window, cx);
        }
        self.taking.take_if(|taking| taking.has_failed(&group));
        let taken = self.taking().filter(|no| group.chosen == Some(*no));
        let taken = taken.and_then(|no| group.variant(no));
        if let Some(variant) = taken {
            let session = variant.session;
            self.taking = None;
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.open_chat(session, cx));
        }
    }

    pub fn pictures(group: &VariantGroup) -> Vec<PathBuf> {
        let variants = group.variants.iter();
        let taken = variants.filter_map(|variant| match &variant.proof.picture {
            VariantPicture::Taken { file, .. } => Some(PathBuf::from(file)),
            VariantPicture::NotYet | VariantPicture::Missing(_) => None,
        });
        taken.filter(|file| file.is_absolute()).collect()
    }

    pub(super) fn compares(&mut self, of: (u8, u8), cx: &mut Context<Self>) {
        let Some(group) = self.group(cx) else {
            return;
        };
        let found = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.diff_of_variants(&group, of, cx));
        let reads = cx.spawn(async move |this, cx| {
            let found = found.await;
            let _ = this.update(cx, |this, cx| {
                if let Some(pair) = this.pair.as_mut().filter(|pair| pair.of == of) {
                    pair.difference = found.map_or(Difference::CannotBeRead, Difference::Is);
                    cx.notify();
                }
            });
        });
        self.pair = Some(Pair {
            of,
            difference: Difference::Looks,
            _reads: reads,
        });
        cx.notify();
    }

    fn walked(
        &mut self,
        event: &KeyDownEvent,
        group: &VariantGroup,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let last = u8::try_from(group.variants.len()).unwrap_or(u8::MAX);
        let at = self.at.unwrap_or_default();
        let to = match event.keystroke.key.as_str() {
            "left" => at.saturating_sub(1).max(1),
            "right" => (at + 1).min(last),
            "escape" if self.pair.is_some() => {
                self.pair = None;
                self.focus.focus(window, cx);
                cx.stop_propagation();
                return cx.notify();
            }
            "space" if self.focus.is_focused(window) => {
                let picture = group.variant(at).map(|variant| &variant.proof.picture);
                if let Some(VariantPicture::Taken { file, .. }) = picture {
                    let (all, file) = (Self::pictures(group), PathBuf::from(file));
                    cx.stop_propagation();
                    open_large(&all, &file, window, cx);
                }
                return;
            }
            "enter" if self.focus.is_focused(window) => {
                if let Some(variant) = group.variant(at) {
                    let session = variant.session;
                    cx.stop_propagation();
                    self.cockpit
                        .update(cx, |cockpit, cx| cockpit.open_chat(session, cx));
                }
                return;
            }
            key => match key.parse::<u8>() {
                Ok(no) if (1..=last).contains(&no) => no,
                _ => return,
            },
        };
        self.at = Some(to);
        cx.stop_propagation();
        cx.notify();
    }
}

impl Render for VariantsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(group) = self.group(cx) else {
            return div().into_any_element();
        };
        let columns = group.variants.len();
        let grid = Grid::of(center_width(&self.cockpit, cx), columns);
        let body = match &self.pair {
            Some(pair) => diff::shown(self, pair, grid, cx).into_any_element(),
            None => rows::rows(self, &group, grid, cx).into_any_element(),
        };
        let column = v_flex()
            .w_full()
            .px(grid.edge)
            .pt(space::S2)
            .pb(space::S8)
            .child(body);
        let feet = self.pair.is_none();
        let feet = feet.then(|| acts::feet(self, &group, grid, window, cx));
        let names = (feet.is_some() && self.names.is_past()).then(|| {
            let line = rows::names(self, &group, grid, cx);
            pinned(ids::VARIANTS_NAMES, line, cx)
        });
        let walks = Arc::clone(&group);
        v_flex()
            .id(ids::VARIANTS_PAGE)
            .role(Role::Group)
            .aria_label(name_of(&group))
            .size_full()
            .track_focus(&self.focus)
            .text_color(cx.theme().foreground)
            .on_key_down(cx.listener(move |this, event, window, cx| {
                this.walked(event, &walks, window, cx);
            }))
            .child(div().flex_1().min_h_0().child(
                page::scrolled(ids::VARIANTS_SCROLL, &self.scroll, column, cx).children(names),
            ))
            .children(feet)
            .test_support()
            .into_any_element()
    }
}
