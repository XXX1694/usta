use std::cell::Cell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::time::Instant;

use ade_core::{ProjectId, SessionId};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, DragMoveEvent, Empty, Entity, Pixels, SharedString,
    TestSupportExt, Window, canvas, div,
};

use super::Sidebar;
use super::floors::{self, Floor};
use crate::column_head::edge;
use crate::commits::{Chronicle, Tree, distance};
use crate::files::Files;
use crate::focus::Keyboard as _;
use crate::look::{ActiveLook as _, Material};
use crate::motion::{Edge, now, turned_at};
use crate::tokens::motion::OPENS;
use crate::tokens::{Type, commits as token, radius, size, space};
use crate::widgets::inline_icon;
use crate::{fill, ids};

const LIST_GIVES_WAY: f32 = 1.;
const TREE_COMES_FIRST: f32 = 10_000.;

pub(super) struct Commits {
    chronicle: Entity<Chronicle>,
    tree: Entity<Tree>,
    pub(super) files: Entity<Files>,
    pub(super) floors: HashMap<ProjectId, Floor>,
    hidden: bool,
    asked: Option<ProjectId>,
    was_open: bool,
    height: Option<Pixels>,
    lit: Option<SessionId>,
    turned: Option<Instant>,
    stood: Rc<Cell<Option<Pixels>>>,
}

struct Border;

fn hair(cx: &App) -> Div {
    edge(cx).bg(cx.look().glass.hair)
}

impl Commits {
    pub(super) fn new(chronicle: Entity<Chronicle>, cx: &mut Context<Sidebar>) -> Self {
        let tree = cx.new(|cx| Tree::new(chronicle.clone(), cx));
        let files = cx.new(|cx| Files::new(chronicle.clone(), cx));
        cx.observe(&tree, |_, _, cx| cx.notify()).detach();
        cx.observe(&files, |_, _, cx| cx.notify()).detach();
        Self {
            chronicle,
            tree,
            files,
            floors: floors::kept(cx),
            hidden: false,
            asked: None,
            was_open: false,
            height: None,
            lit: None,
            turned: None,
            stood: Rc::default(),
        }
    }
}

impl Commits {
    pub(super) fn project(&self, cx: &App) -> Option<ProjectId> {
        self.chronicle.read(cx).project()
    }
}

fn most_of(window: Pixels) -> Pixels {
    let Range { start, end } = token::SMALL_WINDOW;
    let grown = ((window - start) / (end - start)).clamp(0., 1.);
    let share = token::SMALL_SHARE;
    window * (share.start + (share.end - share.start) * grown)
}

impl Sidebar {
    pub fn show_commits(&mut self, shown: bool, cx: &mut Context<Self>) {
        if self.commits_shown(cx) != shown {
            self.commits.turned = Some(turned_at(shown, self.commits.turned, now(cx)));
        }
        let chronicle = self.commits.chronicle.read(cx);
        let (project, has_a_tree) = (chronicle.project(), chronicle.has_a_tree());
        self.commits.asked = project.filter(|_| shown);
        self.commits.was_open = shown;
        self.hide_commits(!shown && has_a_tree != Some(false), cx);
    }

    fn hide_commits(&mut self, hidden: bool, cx: &mut Context<Self>) {
        self.commits.hidden = hidden;
        self.looks_at_its_floor(cx);
        cx.notify();
    }

    fn looks_at_its_floor(&self, cx: &mut Context<Self>) {
        let (is_shown, has_files) = (!self.commits.hidden, self.shows_files(cx));
        self.commits.chronicle.update(cx, |chronicle, cx| {
            chronicle.set_looked_at(is_shown && !has_files, cx);
        });
        self.commits.files.update(cx, |files, cx| {
            files.is_looked_at(is_shown && has_files, cx);
        });
    }

    pub fn commits_shown(&self, cx: &App) -> bool {
        let chronicle = self.commits.chronicle.read(cx);
        let Some(project) = chronicle.project().filter(|_| !self.commits.hidden) else {
            return false;
        };
        if self.shows_files(cx) {
            return true;
        }
        let has_a_tree = chronicle.has_a_tree().unwrap_or(self.commits.was_open);
        self.commits.asked == Some(project) || has_a_tree
    }

    pub fn commits_hidden(&self) -> bool {
        self.commits.hidden
    }

    pub fn commits_height(&self) -> Option<Pixels> {
        self.commits.height
    }

    pub fn restore_commits(
        &mut self,
        hidden: bool,
        height: Option<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.commits.height = height.filter(|height| *height >= token::LEAST);
        self.hide_commits(hidden, cx);
    }

    pub fn focus_commits(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.turns_to(Floor::Commits, cx);
        self.show_commits(true, cx);
        if self.commits_shown(cx) {
            self.commits
                .tree
                .update(cx, |tree, cx| tree.take_keyboard(window, cx));
        }
    }

    pub(super) fn light_its_line(&mut self, id: SessionId, on: bool, cx: &mut Context<Self>) {
        if !on && self.commits.lit != Some(id) {
            return;
        }
        self.commits.lit = on.then_some(id);
        let cockpit = self.cockpit.read(cx);
        let session = self.commits.lit.and_then(|id| cockpit.state().session(id));
        let folder = session.map(|session| session.project_root.clone());
        self.commits
            .tree
            .update(cx, |tree, cx| tree.point_at(folder, cx));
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
        self.looks_at_its_floor(cx);
        let middle = v_flex().relative().flex_1().min_h_0().w_full();
        let list = div().min_h_0().w_full().child(list);
        self.commits.was_open = self.commits_shown(cx);
        let turning = self.turning(window, cx);
        if !self.commits.was_open && turning.is_none() {
            let is_about = self.commits.chronicle.read(cx).project().is_some();
            let head = is_about.then(|| {
                let head = div().relative().flex_none().py(space::S1);
                head.child(hair(cx).top_0()).child(self.floor_head(cx))
            });
            return middle.child(list.flex_1()).children(head);
        }
        let width = self.cockpit.read(cx).fit_widths().sidebar - space::S2 * 2.;
        let tree = match self.shows_files(cx) {
            true => {
                let files = self.commits.files.clone();
                files.update(cx, |files, cx| files.whole(window, cx))
            }
            false => {
                let tree = self.commits.tree.clone();
                tree.update(cx, |tree, cx| tree.whole(width, window, cx))
            }
        };
        if let Some((edge, whole)) = turning {
            let floor = self.floor_on_its_way(tree, edge, whole, cx);
            return middle.child(list.flex_1()).child(floor);
        }
        let most = most_of(window.viewport_size().height);
        let stood = Rc::clone(&self.commits.stood);
        let measure = canvas(
            move |bounds, _, _| stood.set(Some(bounds.size.height)),
            |_, (), _, _| (),
        );
        let floor = v_flex()
            .id(ids::COMMITS_FLOOR)
            .relative()
            .w_full()
            .min_h(token::LEAST)
            .max_h(most.max(token::LEAST))
            .pt(space::S1)
            .child(measure.absolute().size_full())
            .child(self.floor_head(cx))
            .child(div().flex_1().min_h_0().child(tree))
            .when(self.has_a_foot(cx), |floor| {
                floor.child(hair(cx).bottom_0())
            })
            .child(self.border(cx));
        let (list, floor) = match self.commits.height {
            Some(height) => (list.flex_1(), floor.h(height).flex_shrink(1.)),
            None => (
                list.flex_grow(LIST_GIVES_WAY).flex_shrink(1.),
                floor
                    .flex_grow(TREE_COMES_FIRST)
                    .flex_shrink_0()
                    .flex_basis(match self.commits.chronicle.read(cx).has_a_fault() {
                        true => token::WITH_A_FAULT.px(),
                        false => token::LEAST,
                    }),
            ),
        };
        middle
            .on_drag_move(cx.listener(|this, event: &DragMoveEvent<Border>, _, cx| {
                this.drag_border(event, cx);
            }))
            .child(list.min_h(token::BESIDE))
            .child(floor.test_support())
    }

    fn turning(&self, window: &Window, cx: &App) -> Option<(Edge, Pixels)> {
        let since = self.commits.turned.filter(|_| !cx.reduce_motion())?;
        let whole = self.commits.stood.get()?;
        let now = now(cx);
        if now.saturating_duration_since(since) >= OPENS {
            return None;
        }
        window.request_animation_frame();
        Some((Edge::at(self.commits.was_open, Some(since), now), whole))
    }

    fn floor_on_its_way(
        &self,
        tree: AnyElement,
        way: Edge,
        whole: Pixels,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let folded = size::ROW + space::S1 * 2.;
        let head = div()
            .relative()
            .pt(space::S1)
            .bg(cx.look().glass.solid(Material::Chrome))
            .child(self.floor_head(cx));
        div()
            .id(ids::COMMITS_FLOOR)
            .relative()
            .flex_none()
            .w_full()
            .h(folded + (whole - folded) * way.opened)
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(whole - size::ROW - space::S1)
                    .opacity(way.words)
                    .child(tree),
            )
            .child(head)
            .child(hair(cx).top_0())
            .when(self.has_a_foot(cx), |floor| {
                floor.child(hair(cx).bottom_0().opacity(way.words))
            })
            .test_support()
    }

    fn border(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        div()
            .id(ids::COMMITS_BORDER)
            .absolute()
            .top(-token::GRIP / 2.)
            .left_0()
            .right_0()
            .h(token::GRIP)
            .occlude()
            .cursor_row_resize()
            .child(hair(cx).top(token::GRIP / 2.))
            .on_drag(Border, |_, _, _, cx| cx.new(|_| Empty))
            .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                if event.click_count() == 2 && this.commits.height.take().is_some() {
                    cx.notify();
                }
            }))
            .test_support()
    }

    fn drag_border(&mut self, event: &DragMoveEvent<Border>, cx: &mut Context<Self>) {
        let room = event.bounds;
        let wanted = room.bottom() - event.event.position.y;
        let most = (room.size.height - token::BESIDE).max(token::LEAST);
        let height = Some(wanted.clamp(token::LEAST, most).round());
        if self.commits.height != height {
            self.commits.height = height;
            cx.notify();
        }
    }

    fn floor_head(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let shown = self.commits.was_open;
        let chevron = if shown {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        };
        let is_about_commits = !self.shows_files(cx);
        let arrows = (!shown && is_about_commits).then(|| distance(&self.commits.chronicle, cx));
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
            .children(self.floor_words(cx))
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
            .children(arrows.flatten())
            .children(self.adds_a_file(cx))
            .on_click(cx.listener(|this, _, _, cx| {
                let shown = this.commits_shown(cx);
                this.show_commits(!shown, cx);
            }))
            .test_support()
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    #[test]
    fn a_small_window_leaves_most_of_the_room_to_the_sessions() {
        assert_eq!(most_of(px(640.)), px(256.));
        assert_eq!(most_of(px(500.)), px(200.));
        assert_eq!(most_of(px(900.)), px(720.));
        assert!(most_of(px(770.)) > px(256.) && most_of(px(770.)) < px(720.));
    }
}
