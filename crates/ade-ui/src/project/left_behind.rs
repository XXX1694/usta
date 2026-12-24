use std::path::Path;

use ade_core::ProjectId;
use ade_git::{Fate, OnlyHere, Own, TakenOut};
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, Div, FocusHandle, Pixels, ScrollHandle, SharedString, Stateful, TestSupportExt,
    Window, div, point,
};

use super::{ProjectTab, ProjectView};
use crate::cockpit::LeftBehind;
use crate::dialogs::{Decision, decide};
use crate::focus::Keyboard as _;
use crate::format::{counted, disk, split_path};
use crate::ids;
use crate::page::{self, Leaf};
use crate::tokens::{Type, radius, size, space, width};
use crate::words::Words as _;

const MOVE_OUT: &str = "Move files out";
const DELETE_TOO: &str = "Delete files too";
const NOWHERE_ELSE: &str = "Git ignores these files, so only this worktree has them.";
const CUT_FROM_GIT: &str = "This folder has no link to git any more, so only it has these files.";
const A_FOLDER: &str = "this folder";
const BUILDS_NAMED: usize = 3;
const TAKEN_OUT: &str = "Moved out";
const SHOW: &str = "Show in Finder";
const MOST_NAMED: usize = 200;
const ROWS_IN_SIGHT: usize = 6;
const READ_OUT: usize = 20;

impl ProjectView {
    pub(super) fn remove_the_unused(
        &mut self,
        project: ProjectId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tidied = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.tidy_worktrees(project, cx));
        cx.spawn_in(window, async move |this, cx| {
            let left = tidied.await;
            this.update_in(cx, |this, window, cx| {
                this.decide_about(project, left, window, cx);
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn decide_about(
        &mut self,
        project: ProjectId,
        mut left: Vec<LeftBehind>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_looking = self.shown(cx) == Some(project) && self.tab == ProjectTab::Worktrees;
        if left.is_empty() || !is_looking || window.has_active_dialog(cx) {
            return;
        }
        let next = left.remove(0);
        let decision = Decision {
            title: format!("Remove {}?", next.branch.as_deref().unwrap_or(A_FOLDER)).into(),
            answer: MOVE_OUT,
            grave: DELETE_TOO,
        };
        let list = List::of(&next, cx);
        let view = cx.entity();
        let settle = move |fate: Fate| {
            let (view, next, rest) = (view.clone(), next.clone(), left.clone());
            move |window: &mut Window, cx: &mut App| {
                view.update(cx, |this, cx| {
                    this.settle(project, (next.clone(), fate), rest.clone(), window, cx);
                });
            }
        };
        decide(
            decision,
            move |cx| list.shown(cx),
            window,
            cx,
            settle(Fate::MovedOut),
            settle(Fate::Deleted),
        );
    }

    fn settle(
        &mut self,
        project: ProjectId,
        decided: (LeftBehind, Fate),
        rest: Vec<LeftBehind>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let removed = self.cockpit.update(cx, |cockpit, cx| {
            cockpit.remove_worktree(project, decided, cx)
        });
        cx.spawn_in(window, async move |this, cx| {
            removed.await;
            this.update_in(cx, |this, window, cx| {
                this.decide_about(project, rest, window, cx);
            })
            .ok();
        })
        .detach();
    }
}

struct List {
    named: Vec<Own>,
    more: usize,
    why: &'static str,
    builds: Option<SharedString>,
    read_out: SharedString,
    scroll: ScrollHandle,
    focus: FocusHandle,
}

impl List {
    fn of(left: &LeftBehind, cx: &App) -> Self {
        let files = &left.files;
        let named: Vec<Own> = files.found.iter().take(MOST_NAMED).cloned().collect();
        let shown: usize = named.iter().map(|own| own.files).sum();
        Self {
            more: files.files() - shown,
            why: match left.branch {
                Some(_) => NOWHERE_ELSE,
                None => CUT_FROM_GIT,
            },
            builds: builds_that_go(&files.builds).map(Into::into),
            read_out: read_out(files).into(),
            named,
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle().tab_stop(true),
        }
    }

    fn shown(&self, cx: &App) -> impl IntoElement + use<> {
        let quiet = cx.theme().muted_foreground;
        let rows = self.named.iter().map(|own| line(own, cx));
        let more = (self.more > 0).then(|| {
            row()
                .type_body()
                .text_color(quiet)
                .child(format!("and {}", counted(self.more, "more file")))
        });
        let list = v_flex()
            .id(ids::LEFT_BEHIND)
            .aria_label(self.read_out.clone())
            .mx(-space::S2)
            .px(space::S2)
            .rounded(radius::MD)
            .max_h(size::ROW_SM * ROWS_IN_SIGHT as f32 + size::ROW_SM / 2.)
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(rows)
            .children(more)
            .when(self.named.len() > ROWS_IN_SIGHT, |list| {
                let scroll = self.scroll.clone();
                list.track_focus(&self.focus).keyboard_stop(cx).on_key_down(
                    move |event, window, _| {
                        if roll(&scroll, &event.keystroke.key) {
                            window.refresh();
                        }
                    },
                )
            })
            .test_support();
        v_flex()
            .w_full()
            .gap(space::S3)
            .child(self.why)
            .child(list)
            .children(self.builds.clone().map(|builds| page::hint(builds, cx)))
    }
}

fn builds_that_go(builds: &[String]) -> Option<String> {
    let named = builds.iter().take(BUILDS_NAMED).cloned();
    let named: Vec<String> = named.collect();
    let more = builds.len() - named.len();
    let verb = if builds.len() == 1 { "is" } else { "are" };
    let last = match more {
        0 => None,
        1 => Some("1 more build folder".to_owned()),
        more => Some(format!("{more} more build folders")),
    };
    let all: Vec<String> = named.into_iter().chain(last).collect();
    let (last, others) = all.split_last()?;
    Some(match others {
        [] => format!("{last} {verb} deleted with it."),
        others => format!("{} and {last} {verb} deleted with it.", others.join(", ")),
    })
}

fn read_out(files: &OnlyHere) -> String {
    let named: Vec<&str> = files
        .found
        .iter()
        .take(READ_OUT)
        .map(|own| own.path.as_str())
        .collect();
    format!("{}: {}", counted(files.files(), "file"), named.join(", "))
}

fn roll(scroll: &ScrollHandle, key: &str) -> bool {
    let by = match key {
        "down" => -size::ROW_SM,
        "up" => size::ROW_SM,
        _ => return false,
    };
    let (at, last) = (scroll.offset(), scroll.max_offset());
    let to = (at.y + by).clamp(-last.y, Pixels::ZERO);
    scroll.set_offset(point(at.x, to));
    true
}

fn row() -> Div {
    h_flex().w_full().h(size::ROW_SM).flex_none().gap(space::S3)
}

fn line(own: &Own, cx: &App) -> Div {
    let quiet = cx.theme().muted_foreground;
    let (folder, name) = split_path(&own.path);
    let name = match own.is_folder {
        true => format!("{name}/"),
        false => name.to_owned(),
    };
    let count = own.is_folder.then(|| counted(own.files, "file"));
    let beside = count.unwrap_or_else(|| folder.trim_end_matches('/').to_owned());
    row()
        .child(
            div()
                .type_body()
                .text_color(cx.theme().foreground)
                .flex_shrink_1()
                .min_w_0()
                .truncate()
                .child(SharedString::from(name)),
        )
        .child(match beside.is_empty() {
            true => div().flex_1(),
            false => page::hint(beside, cx).flex_1().min_w(space::S12).truncate(),
        })
        .child(
            div()
                .type_meta()
                .tabular()
                .flex_none()
                .w(width::FIGURE)
                .text_right()
                .text_color(quiet)
                .child(disk(own.bytes)),
        )
}

pub(super) fn taken_out(folders: &[TakenOut], leaf: Leaf, cx: &App) -> Option<Div> {
    let rows = folders.iter().map(|folder| taken_out_row(folder, cx));
    (!folders.is_empty()).then(|| page::section(leaf, TAKEN_OUT, rows, cx))
}

fn taken_out_row(folder: &TakenOut, cx: &App) -> Stateful<Div> {
    let path = folder.path.clone();
    let name = path.file_name().map(Path::new).unwrap_or(&path);
    page::entry(ids::taken_out(&folder.path))
        .py(space::S2)
        .gap(space::S4)
        .child(
            div()
                .type_body()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(name.to_string_lossy().into_owned()),
        )
        .child(
            Button::new(ids::taken_out_shown(&folder.path))
                .label(SHOW)
                .word(cx.theme().foreground, cx)
                .mx(-space::S2)
                .on_click(move |_, _, cx| cx.reveal_path(&path)),
        )
        .child(
            page::hint(disk(folder.bytes), cx)
                .tabular()
                .flex_none()
                .w(width::FIGURE)
                .text_right(),
        )
}

#[cfg(test)]
mod tests {
    use super::builds_that_go;

    fn told(builds: &[&str]) -> Option<String> {
        let builds: Vec<String> = builds.iter().map(|build| (*build).to_owned()).collect();
        builds_that_go(&builds)
    }

    #[test]
    fn the_builds_that_go_are_named_in_one_line() {
        assert_eq!(told(&[]), None);
        assert_eq!(
            told(&["build"]).as_deref(),
            Some("build is deleted with it.")
        );
        assert_eq!(
            told(&["build", "node_modules"]).as_deref(),
            Some("build and node_modules are deleted with it.")
        );
        assert_eq!(
            told(&["a/build", "build", "out", "target"]).as_deref(),
            Some("a/build, build, out and 1 more build folder are deleted with it.")
        );
    }
}
