use ade_git::ChangeKind;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, SharedString, TestSupportExt, div};

use super::desk::How;
use super::page::CodePage;
use crate::board::capital;
use crate::files::mark_ink;
use crate::files::marks::Mark;
use crate::focus::Keyboard as _;
use crate::tokens::{Type, radius, size, space};
use crate::words::Words as _;
use crate::{fill, ids, tip};

const MOST_SHOWN: usize = 8;

struct Changed {
    path: String,
    mark: Mark,
}

fn changed(page: &CodePage, cx: &Context<CodePage>) -> Vec<Changed> {
    let cockpit = page.cockpit.read(cx);
    let session = cockpit.selected_session();
    let view = session.and_then(|session| cockpit.git_of(session));
    let files = view.into_iter().flat_map(|view| &view.files);
    let mut all: Vec<Changed> = Vec::new();
    for file in files.filter(|file| file.kind != ChangeKind::Deleted) {
        if all.iter().any(|known| known.path == file.path) {
            continue;
        }
        let mark = match file.kind {
            ChangeKind::Added | ChangeKind::Untracked => Mark::Added,
            _ => Mark::Modified,
        };
        let path = file.path.clone();
        all.push(Changed { path, mark });
    }
    all.truncate(MOST_SHOWN);
    all
}

fn row(file: Changed, cx: &Context<CodePage>) -> impl IntoElement + use<> {
    let (folder, name) = file.path.rsplit_once('/').unwrap_or(("", &file.path));
    let (folder, name) = (folder.to_owned(), name.to_owned());
    let hover = fill::hover(cx);
    let path = file.path.clone();
    h_flex()
        .id(ids::code_changed(&file.path))
        .h(size::ROW)
        .px(space::S3)
        .gap(space::S2)
        .rounded(radius::MD)
        .keyboard_stop(cx)
        .hover(move |row| row.bg(hover))
        .on_click(cx.listener(move |page, _, window, cx| {
            let session = page.cockpit.read(cx).selected_session();
            if let Some(root) = session.map(|session| session.project_root.clone()) {
                page.open(&root.join(&path), How::ToStay, window, cx);
            }
        }))
        .child(
            div()
                .flex_none()
                .type_body()
                .text_color(cx.theme().foreground)
                .child(SharedString::from(name)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_note()
                .text_color(fill::idle(cx))
                .child(SharedString::from(folder)),
        )
        .child(
            div()
                .id(ids::code_changed_mark(&file.path))
                .flex_none()
                .type_note()
                .text_color(mark_ink(Some(file.mark), cx))
                .child(file.mark.letter())
                .tooltip(tip::shown(capital(file.mark.spoken())))
                .test_support(),
        )
        .test_support()
}

pub(super) fn nothing(page: &CodePage, cx: &Context<CodePage>) -> impl IntoElement + use<> {
    let files: Vec<_> = changed(page, cx)
        .into_iter()
        .map(|file| row(file, cx))
        .collect();
    let open = Button::new(ids::CODE_OPEN_FILE)
        .label(say::code::open_file_dots())
        .offered(cx.theme().foreground, cx)
        .on_click(cx.listener(|page, _, window, cx| page.asks_for_a_file(window, cx)));
    v_flex()
        .id(ids::CODE_NOTHING)
        .size_full()
        .items_center()
        .justify_center()
        .gap(space::S5)
        .child(
            div()
                .type_body()
                .text_color(cx.theme().muted_foreground)
                .child(say::code::no_open_files()),
        )
        .child(
            v_flex()
                .w(crate::theme::layout::ALERT_WIDTH)
                .children(files),
        )
        .child(open)
        .test_support()
}
