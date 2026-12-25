use std::collections::HashMap;

use ade_core::ProjectId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, TestSupportExt, Window, div};

use super::Sidebar;
use crate::closed::Part;
use crate::files::Files;
use crate::focus::Keyboard as _;
use crate::tokens::space;
use crate::{fill, ids, layout_memory};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Floor {
    Files,
    #[default]
    Commits,
}

impl Floor {
    fn words(self) -> &'static str {
        match self {
            Floor::Files => say::code::files(),
            Floor::Commits => say::commands::commits(),
        }
    }

    fn id(self) -> &'static str {
        match self {
            Floor::Files => ids::FLOOR_FILES,
            Floor::Commits => ids::FLOOR_COMMITS,
        }
    }
}

pub(super) fn kept(cx: &App) -> HashMap<ProjectId, Floor> {
    let with_files = layout_memory::current(cx).with_files.into_iter();
    with_files.map(|project| (project, Floor::Files)).collect()
}

impl Sidebar {
    pub fn files(&self) -> &Entity<Files> {
        &self.commits.files
    }

    pub(super) fn shows_files(&self, cx: &App) -> bool {
        Part::Code.is_open() && self.floor(cx) == Floor::Files
    }

    pub fn commits_in_view(&self, cx: &App) -> bool {
        !self.shows_files(cx) && self.commits_shown(cx)
    }

    fn floor(&self, cx: &App) -> Floor {
        let project = self.commits.project(cx);
        let chosen = project.and_then(|project| self.commits.floors.get(&project));
        chosen.copied().unwrap_or_default()
    }

    pub fn turns_to(&mut self, floor: Floor, cx: &mut Context<Self>) {
        let Some(project) = self.commits.project(cx) else {
            return;
        };
        if self.commits.floors.insert(project, floor) != Some(floor) {
            layout_memory::change(cx, |kept| {
                kept.with_files.retain(|known| *known != project);
                if floor == Floor::Files {
                    kept.with_files.push(project);
                }
            });
            let is_shown = !self.commits_hidden();
            self.show_commits(is_shown, cx);
        }
    }

    pub fn focus_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.turns_to(Floor::Files, cx);
        self.show_commits(true, cx);
        self.commits
            .files
            .update(cx, |files, cx| files.take_keyboard(window, cx));
    }

    pub(super) fn floor_words(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        if !Part::Code.is_open() {
            return vec![Floor::Commits.words().into_any_element()];
        }
        let chosen = self.floor(cx);
        let word = |floor: Floor| {
            let is_chosen = floor == chosen;
            let ink = match is_chosen {
                true => cx.theme().foreground,
                false => fill::idle(cx),
            };
            let word = div()
                .id(floor.id())
                .flex_none()
                .pr(space::S2)
                .text_color(ink)
                .aria_selected(is_chosen)
                .child(floor.words());
            match is_chosen {
                true => word.test_support().into_any_element(),
                false => word
                    .keyboard_stop(cx)
                    .on_click(cx.listener(move |sidebar, _, window, cx| {
                        cx.stop_propagation();
                        match floor {
                            Floor::Files => sidebar.focus_files(window, cx),
                            Floor::Commits => sidebar.focus_commits(window, cx),
                        }
                    }))
                    .test_support()
                    .into_any_element(),
            }
        };
        vec![word(Floor::Files), word(Floor::Commits)]
    }

    pub(super) fn adds_a_file(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if !self.shows_files(cx) || self.commits_hidden() {
            return None;
        }
        let add = Button::new(ids::FILES_ADD)
            .ghost()
            .xsmall()
            .icon(IconName::Plus)
            .text_color(fill::idle(cx))
            .tooltip(say::code::new_file())
            .on_click(cx.listener(|sidebar, _, window, cx| {
                cx.stop_propagation();
                sidebar.commits.files.update(cx, |files, cx| {
                    files.names_a_new_here(false, window, cx);
                });
            }));
        Some(add.into_any_element())
    }
}
