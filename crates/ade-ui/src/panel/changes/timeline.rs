use ade_core::{DiffStat, SessionId, TaskSession};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Pixels, div};

use super::footer::without_git;
use super::head::{Listed, pinned_head, section, sunk};
use crate::code::code_rows;
use crate::panel::Panel;
use crate::panel::outputs::FileView;
use crate::syntax::Lang;
use crate::widgets::empty_state;

const EMPTY: &str = "No changes yet";
const EMPTY_NOTE: &str = "Files the agent edits show here with their diff.";
const LOOSE_NOTE: &str = "Files the agent edits show here. This folder is not a git repository, so nothing can be committed.";

pub(super) fn changes(
    panel: &Panel,
    session: &TaskSession,
    files: &[FileView],
    cx: &Context<Panel>,
) -> AnyElement {
    let loose = panel.cockpit.read(cx).has_no_repository(session);
    if files.is_empty() {
        let note = if loose { LOOSE_NOTE } else { EMPTY_NOTE };
        return empty_state(EMPTY, Some(note.into()), None, cx).into_any_element();
    }
    let stat = DiffStat {
        added: files.iter().map(|file| file.added).sum(),
        removed: files.iter().map(|file| file.removed).sum(),
        files: u32::try_from(files.len()).unwrap_or(u32::MAX),
    };
    v_flex()
        .size_full()
        .child(div().flex_1().min_h_0().child(super::file_rows(panel, cx)))
        .child(without_git(stat, panel.viewed_files(), loose, cx))
        .into_any_element()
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
    let body = (!listed.viewed(panel))
        .then(|| sunk(cx).children(code_rows(&file.lines, Lang::of_path(&file.path), cx)));
    section(&listed, None, body, panel, cx)
}
