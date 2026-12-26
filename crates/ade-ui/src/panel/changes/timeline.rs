use std::rc::Rc;

use ade_core::{DiffStat, SessionId, TaskSession};
use ade_words as say;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Pixels, div};

use super::footer::without_git;
use super::git::noted;
use super::head::{Listed, pinned_head, section, sunk};
use crate::code::code_rows;
use crate::demo;
use crate::fault::{Fault, Notice};
use crate::ids;
use crate::panel::Panel;
use crate::panel::outputs::FileView;
use crate::syntax::Lang;
use crate::tokens::space;
use crate::widgets::empty_state;

pub(super) fn changes(
    panel: &Panel,
    session: &TaskSession,
    files: &[Rc<FileView>],
    cx: &Context<Panel>,
) -> AnyElement {
    let cockpit = panel.cockpit.read(cx);
    let loose = cockpit.has_no_repository(session);
    let nothing = match cockpit.is_reading_git_of(session) {
        true => say::panel::reading_folder_dots(),
        false => say::panel::no_changes_yet(),
    };
    if let Some(unread) = cockpit
        .fault_of_reading(session.id)
        .filter(|_| files.is_empty())
    {
        return unopened(unread, panel).into_any_element();
    }
    if files.is_empty() && !loose {
        return empty_state(nothing, None, cx).into_any_element();
    }
    let body = match files.is_empty() {
        true => empty_state(say::panel::no_changes_yet(), None, cx).into_any_element(),
        false => super::file_rows(panel, cx),
    };
    let stat = DiffStat {
        added: files.iter().map(|file| file.added).sum(),
        removed: files.iter().map(|file| file.removed).sum(),
        files: u32::try_from(files.len()).unwrap_or(u32::MAX),
    };
    v_flex()
        .size_full()
        .child(div().flex_1().min_h_0().child(body))
        .children(noted(panel, session.id, panel.yields(cx), cx))
        .child(without_git(
            session.id,
            stat,
            panel.viewed_files(),
            loose && !demo::is_here(cx),
            cx,
        ))
        .into_any_element()
}

fn unopened(fault: Fault, panel: &Panel) -> Div {
    div()
        .size_full()
        .px(space::S5)
        .py(space::S5)
        .child(Notice::new(ids::GIT, fault, &panel.cockpit))
}

fn listed(session: SessionId, at: usize, file: &FileView, content: u64) -> Listed<'_> {
    Listed {
        session,
        path: &file.path,
        place: at,
        first: at == 0,
        pinned: false,
        staged: false,
        added: file.added,
        removed: file.removed,
        content,
    }
}

pub(super) fn pinned(
    panel: &Panel,
    session: SessionId,
    at: usize,
    file: &FileView,
    content: u64,
    shift: Pixels,
    cx: &Context<Panel>,
) -> AnyElement {
    let listed = Listed {
        pinned: true,
        ..listed(session, at, file, content)
    };
    pinned_head(&listed, None, shift, panel, cx)
}

pub(super) fn file_section(
    panel: &Panel,
    session: SessionId,
    at: usize,
    file: &FileView,
    content: u64,
    cx: &Context<Panel>,
) -> AnyElement {
    let listed = listed(session, at, file, content);
    let body = || sunk(cx).children(code_rows(file.lines(), Lang::of_path(&file.path), cx));
    let body = panel.folded(session, &file.path, listed.viewed(panel), body, cx);
    section(&listed, None, body, panel, cx)
}
