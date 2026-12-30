use std::mem;
use std::path::{Path, PathBuf};

use ade_words as say;
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, Pixels, TestSupportExt, Window, div};
use serde::{Deserialize, Serialize};

use super::CodePage;
use crate::cockpit::CenterView;
use crate::editor::desk::How;
use crate::editor::document::Document;
use crate::editor::nothing;
use crate::ids;
use crate::theme::layout;
use crate::toasts::{self, Toast};

const ROOM_FOR_TWO: Pixels = layout::TWO_CODE_AREAS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    fn across(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Sidebar {
    Untouched,
    Hidden,
    GivenBack,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Areas {
    front: PathBuf,
    other: Option<PathBuf>,
    front_is: Side,
    sidebar: Sidebar,
}

impl Areas {
    fn goes_along(mut self, front: &Path, is_open: impl Fn(&Path) -> bool) -> Option<Self> {
        if front != self.front {
            let left = mem::replace(&mut self.front, front.to_owned());
            if self.other.as_deref().is_none_or(|other| other == front) {
                self.other = Some(left);
                self.front_is = self.front_is.across();
            }
        }
        let still_stands = self.other.as_deref().is_none_or(is_open);
        still_stands.then_some(self)
    }

    pub(super) fn moves(&mut self, was: &Path, is: &Path) {
        for path in self.other.iter_mut().chain([&mut self.front]) {
            if path == was {
                is.clone_into(path);
            }
        }
    }
}

impl CodePage {
    pub fn other_area(&self) -> Option<&Path> {
        self.areas.as_ref()?.other.as_deref()
    }

    pub fn side_in_front(&self) -> Option<Side> {
        self.areas.as_ref().map(|areas| areas.front_is)
    }

    fn has_room_for_two(&self, cx: &App) -> bool {
        self.cockpit.read(cx).code_width() >= ROOM_FOR_TWO
    }

    pub(in crate::editor) fn is_in_two(&self, cx: &App) -> bool {
        self.areas.is_some() && !self.is_hunting() && self.has_room_for_two(cx)
    }

    pub(in crate::editor) fn place_of_the_agent(&self, cx: &App) -> Option<&Path> {
        match self.is_in_two(cx) {
            true => self.other_area(),
            false => self.path_in_front(),
        }
    }

    pub(in crate::editor) fn page_of_the_agent(&self, cx: &App) -> Option<&Entity<Document>> {
        self.document(self.place_of_the_agent(cx)?)
    }

    pub(in crate::editor) fn is_touched(
        &mut self,
        document: &Entity<Document>,
        cx: &mut Context<Self>,
    ) {
        document.update(cx, |document, _| document.is_moved_by_a_hand());
        if self.page_of_the_agent(cx) == Some(document) {
            self.lets_the_agent_go(cx);
        }
    }

    fn is_a_tab(&self, path: &Path) -> bool {
        self.desk.tabs().iter().any(|tab| tab.path == path)
    }

    pub fn splits(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(front) = self.path_in_front().map(Path::to_owned) else {
            return;
        };
        if let Some(areas) = &self.areas {
            let across = areas.front_is.across();
            return self.turns_to(across, window, cx);
        }
        let hides = !self.has_room_for_two(cx)
            && self.cockpit.update(cx, |cockpit, cx| {
                cockpit.hides_the_sidebar_for(ROOM_FOR_TWO, cx)
            });
        if !hides && !self.has_room_for_two(cx) {
            return toasts::push(Toast::info(say::code::no_room_for_two()), window, cx);
        }
        let mut recent = self.desk.recent().iter();
        let other = recent.find(|path| **path != front && self.is_a_tab(path));
        let other = other.cloned();
        for path in other.iter().chain([&front]) {
            self.desk.keep(path);
        }
        self.areas = Some(Areas {
            front,
            other,
            front_is: Side::Left,
            sidebar: match hides {
                true => Sidebar::Hidden,
                false => Sidebar::Untouched,
            },
        });
        self.remembers_soon(cx);
        cx.notify();
    }

    pub fn joins(&mut self, cx: &mut Context<Self>) {
        let Some(areas) = self.areas.take() else {
            return;
        };
        if areas.sidebar == Sidebar::Hidden {
            let cockpit = self.cockpit.clone();
            cx.defer(move |cx| cockpit.update(cx, |cockpit, cx| cockpit.show_sidebar(cx)));
        }
        self.remembers_soon(cx);
        cx.notify();
    }

    pub(super) fn lends_the_sidebar(&mut self, cx: &mut Context<Self>) {
        let is_here = self.cockpit.read(cx).view() == CenterView::Code;
        let Some(areas) = &mut self.areas else {
            return;
        };
        match (areas.sidebar, is_here) {
            (Sidebar::Hidden, false) => {
                areas.sidebar = Sidebar::GivenBack;
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.show_sidebar(cx));
            }
            (Sidebar::GivenBack, true) => {
                areas.sidebar = Sidebar::Hidden;
                self.cockpit.update(cx, |cockpit, cx| {
                    cockpit.hides_the_sidebar_for(ROOM_FOR_TWO, cx);
                });
            }
            _ => {}
        }
    }

    pub fn turns_to(&mut self, side: Side, window: &mut Window, cx: &mut Context<Self>) {
        if self.areas.as_ref().is_some_and(|it| it.front_is != side) {
            self.turns_across(cx);
            self.takes_the_keyboard(window, cx);
        }
    }

    fn turns_across(&mut self, cx: &mut Context<Self>) {
        let Some(other) = self.other_area().map(Path::to_owned) else {
            return;
        };
        self.leaves_a_trail(cx);
        self.lets_the_agent_go(cx);
        self.desk.open(&other, How::Preview);
        self.settles_the_areas(cx);
        self.remembers_soon(cx);
        cx.notify();
    }

    pub(in crate::editor) fn shows_in_the_other(
        &mut self,
        path: &Path,
        how: How,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(front) = self.desk.front().map(Path::to_owned) else {
            return;
        };
        self.desk.keep(&front);
        self.wakes(path, window, cx);
        let left = self.desk.open(path, how);
        self.desk.open(&front, How::Preview);
        if let Some(areas) = &mut self.areas {
            areas.other = Some(path.to_owned());
        }
        if let Some(left) = left {
            self.lets_go(&left, window, cx);
        }
    }

    fn settles_the_areas(&mut self, cx: &mut Context<Self>) {
        let Some(areas) = self.areas.clone() else {
            return;
        };
        let front = self.desk.front();
        let settled = front.and_then(|front| areas.goes_along(front, |path| self.is_a_tab(path)));
        match settled {
            Some(settled) => self.areas = Some(settled),
            None => self.joins(cx),
        }
    }

    pub(super) fn in_two(
        &mut self,
        front: Vec<AnyElement>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        if !self.is_hunting() {
            self.settles_the_areas(cx);
        }
        let Some(front_is) = self.side_in_front().filter(|_| self.is_in_two(cx)) else {
            return front;
        };
        let path = self.other_area().map(Path::to_owned);
        if let Some(path) = &path {
            self.wakes(path, window, cx);
        }
        let document = path.and_then(|path| self.document(&path).cloned());
        let other = match document {
            Some(document) => {
                let blocks = self.places_in(&document, window, cx);
                document.update(cx, |document, cx| document.shows_where_it_goes(window, cx));
                let shown = self.shows(&document, blocks, cx);
                let parts = shown.len();
                document.update(cx, |document, cx| document.stands_under(parts, window, cx));
                shown
            }
            None => vec![nothing::nothing(self, cx).into_any_element()],
        };
        let (left, right) = match front_is {
            Side::Left => (front, other),
            Side::Right => (other, front),
        };
        let both = h_flex()
            .flex_1()
            .min_h_0()
            .items_stretch()
            .child(area(Side::Left, left, cx))
            .child(div().flex_none().w(layout::HAIRLINE).bg(cx.theme().border))
            .child(area(Side::Right, right, cx));
        vec![both.into_any_element()]
    }
}

fn area(side: Side, inside: Vec<AnyElement>, cx: &Context<CodePage>) -> impl IntoElement + use<> {
    let id = match side {
        Side::Left => ids::CODE_LEFT,
        Side::Right => ids::CODE_RIGHT,
    };
    v_flex()
        .id(id)
        .flex_1()
        .min_w_0()
        .children(inside)
        .capture_any_mouse_down(cx.listener(move |page, _, _, cx| {
            if page.side_in_front() == Some(side.across()) {
                page.turns_across(cx);
            }
        }))
        .test_support()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn areas(other: Option<&str>) -> Areas {
        Areas {
            front: "a".into(),
            other: other.map(PathBuf::from),
            front_is: Side::Left,
            sidebar: Sidebar::Untouched,
        }
    }

    fn after(other: Option<&str>, front: &str, open: &[&str]) -> Option<(String, Side)> {
        let is_open = |path: &Path| open.iter().any(|open| Path::new(open) == path);
        let areas = areas(other).goes_along(Path::new(front), is_open)?;
        let other = areas.other.unwrap_or_default();
        Some((other.display().to_string(), areas.front_is))
    }

    #[test]
    fn the_areas_change_places_with_what_is_in_front() {
        let told = |path: &str, side| Some((path.to_owned(), side));
        let all = ["a", "b", "c"];
        assert_eq!(after(Some("b"), "a", &all), told("b", Side::Left));
        assert_eq!(after(Some("b"), "b", &all), told("a", Side::Right));
        assert_eq!(after(Some("b"), "c", &all), told("b", Side::Left));
        assert_eq!(after(None, "c", &all), told("a", Side::Right));
        assert_eq!(after(None, "a", &all), told("", Side::Left));
        assert_eq!(after(None, "c", &["c"]), None, "an empty area goes too");
        assert_eq!(after(Some("b"), "a", &["a"]), None, "it was closed");
        assert_eq!(after(Some("b"), "b", &["b"]), None, "the front was closed");
    }

    #[test]
    fn a_renamed_file_stays_in_its_area() {
        let mut areas = areas(Some("b"));
        areas.moves(Path::new("b"), Path::new("z"));
        assert_eq!(areas.other.as_deref(), Some(Path::new("z")));
        assert_eq!(areas.front, Path::new("a"));
    }
}
