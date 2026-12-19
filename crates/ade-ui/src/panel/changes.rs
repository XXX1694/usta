use ade_core::{FileChange, SessionId, TaskSession};
use gpui_kit::component::button::Button;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, TestSupportExt, div};

use super::Panel;
use crate::detail::{DetailLine, clip, diff_lines};
use crate::format::{counted, split_path};
use crate::ids;
use crate::theme::layout;
use crate::widgets::{code_block, diff_stat, mono, quiet, status_chip};

const GIT_HINT: &str = "Commit, pull request and merge arrive with git review";
const EMPTY: &str = "No changes yet.";

pub(super) fn changes(
    panel: &Panel,
    session: &TaskSession,
    files: &[FileChange],
    cx: &Context<Panel>,
) -> AnyElement {
    if files.is_empty() {
        return quiet(EMPTY, cx).into_any_element();
    }
    let theme = cx.theme();
    let added: u32 = files.iter().map(|file| file.added).sum();
    let removed: u32 = files.iter().map(|file| file.removed).sum();
    v_flex()
        .size_full()
        .child(
            h_flex()
                .flex_none()
                .h_10()
                .px_3()
                .gap_3()
                .child(diff_stat(added, removed, true, cx))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(counted(files.len(), "file"))),
                )
                .child(div().flex_1())
                .child(status_chip(
                    session.agent_status,
                    ids::pulse("changes", session.id),
                    cx,
                )),
        )
        .child(
            div().flex_1().min_h_0().child(
                v_flex()
                    .id(ids::CHANGES_SCROLL)
                    .size_full()
                    .children(
                        files
                            .iter()
                            .map(|file| file_section(panel, session.id, file, cx)),
                    )
                    .overflow_y_scrollbar(),
            ),
        )
        .child(
            h_flex()
                .flex_none()
                .h_12()
                .px_3()
                .gap_2()
                .border_t_1()
                .border_color(theme.border)
                .child(action(ids::CHANGES_COMMIT, "Commit"))
                .child(action(ids::CHANGES_OPEN_PR, "Open PR"))
                .child(div().flex_1())
                .child(action(ids::CHANGES_MERGE_SLOT, "Merge slot")),
        )
        .into_any_element()
}

fn action(id: &'static str, label: &'static str) -> Button {
    Button::new(id)
        .small()
        .label(label)
        .disabled(true)
        .tooltip(GIT_HINT)
}

fn file_section(
    panel: &Panel,
    session: SessionId,
    file: &FileChange,
    cx: &Context<Panel>,
) -> AnyElement {
    let theme = cx.theme();
    let viewed = panel.is_viewed(session, &file.path);
    let (directory, name) = split_path(&file.path);
    let path = file.path.clone();
    let lines: Vec<DetailLine> = file
        .hunks
        .iter()
        .flat_map(|hunk| diff_lines(hunk))
        .collect();
    let lines = clip(lines, layout::DIFF_LINES);
    v_flex()
        .id(ids::changed_file(&file.path))
        .w_full()
        .border_t_1()
        .border_color(theme.border)
        .child(
            h_flex()
                .h_9()
                .px_3()
                .gap_3()
                .child(
                    h_flex()
                        .flex_1()
                        .min_w_0()
                        .child(
                            mono(directory.to_owned(), cx)
                                .min_w_0()
                                .truncate()
                                .text_color(theme.muted_foreground),
                        )
                        .child(mono(name.to_owned(), cx).flex_none()),
                )
                .child(diff_stat(file.added, file.removed, true, cx))
                .child(
                    Checkbox::new(ids::viewed(&file.path))
                        .small()
                        .label("Viewed")
                        .checked(viewed)
                        .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                            this.set_viewed(session, path.clone(), *checked, cx);
                        })),
                ),
        )
        .when(!viewed, |section| {
            section.child(div().px_3().pb_3().child(code_block(&lines, cx)))
        })
        .test_support()
        .into_any_element()
}
