use crate::widgets::Idle as _;
use ade_core::SessionId;
use ade_git::{ChangeKind, FileDiff, Hunk};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, TestSupportExt, div};

use super::comment::{left_behind, targeted};
use super::lines::{Shown, split_rows};
use super::shelf::Drawn;
use crate::cockpit::GitAction;
use crate::code::gutter;
use crate::format::{counted, split_path};
use crate::ids;
use crate::panel::Panel;
use crate::theme::layout;
use crate::tokens::{Type, size, space};
use crate::widgets::{diff_stat, mono};

fn marker(file: &FileDiff) -> Option<String> {
    let kind = kind_of(file);
    match (kind, file.staged) {
        (Some(kind), true) => Some(format!("{kind}, staged")),
        (None, true) => Some("staged".to_owned()),
        (kind, false) => kind,
    }
}

fn kind_of(file: &FileDiff) -> Option<String> {
    if file.binary {
        return Some("binary".to_owned());
    }
    if file.too_large {
        return Some("too large to show".to_owned());
    }
    match file.kind {
        ChangeKind::Added | ChangeKind::Untracked => Some("new".to_owned()),
        ChangeKind::Deleted => Some("deleted".to_owned()),
        ChangeKind::Renamed => Some(match &file.old_path {
            Some(old) => format!("renamed from {old}"),
            None => "renamed".to_owned(),
        }),
        ChangeKind::Conflicted => Some("conflict".to_owned()),
        ChangeKind::TypeChanged => Some("type changed".to_owned()),
        ChangeKind::Modified => None,
    }
}

pub(super) fn file_section(
    panel: &Panel,
    session: SessionId,
    drawn: &Drawn,
    file: &FileDiff,
    content: u64,
    busy: bool,
    cx: &Context<Panel>,
) -> AnyElement {
    let theme = cx.theme();
    let viewed = panel.is_viewed(session, &file.path, content);
    let (directory, name) = split_path(&file.path);
    let (seen, staged, dropped) = (file.path.clone(), file.path.clone(), drawn.clone());
    let was_staged = file.staged;
    v_flex()
        .id(ids::changed_file(&file.path))
        .w_full()
        .border_t_1()
        .border_color(theme.border)
        .child(
            h_flex()
                .h(size::ROW_XL)
                .px(space::S3)
                .gap(space::S3)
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
                        .child(mono(name.to_owned(), cx).min_w_0().truncate())
                        .children(marker(file).map(|marker| {
                            div()
                                .flex_none()
                                .pl(space::S2)
                                .type_meta()
                                .text_color(theme.muted_foreground)
                                .child(SharedString::from(marker))
                        })),
                )
                .child(diff_stat(file.added, file.removed, true, cx))
                .child(
                    Button::new(ids::staged(&file.path))
                        .ghost()
                        .icon(if was_staged {
                            IconName::Minus
                        } else {
                            IconName::Plus
                        })
                        .tooltip(if was_staged {
                            "Take this file out of the next commit"
                        } else {
                            "Stage this file for the next commit"
                        })
                        .idle(cx, busy)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let action = if was_staged {
                                GitAction::Unstage(staged.clone())
                            } else {
                                GitAction::Stage(staged.clone())
                            };
                            this.act(session, action, cx);
                        })),
                )
                .child(
                    Checkbox::new(ids::viewed(&file.path))
                        .small()
                        .label("Viewed")
                        .checked(viewed)
                        .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                            this.set_viewed(session, seen.clone(), checked.then_some(content), cx);
                        })),
                )
                .child(
                    Button::new(ids::discard(&file.path))
                        .ghost()
                        .icon(IconName::Undo2)
                        .tooltip("Discard the changes in this file")
                        .idle(cx, busy)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if let Some(file) = dropped.file() {
                                this.confirm_discard(session, file, window, cx);
                            }
                        })),
                ),
        )
        .when(!viewed, |section| {
            section.child(hunks(panel, session, drawn, file, busy, cx))
        })
        .test_support()
        .into_any_element()
}

fn hunks(
    panel: &Panel,
    session: SessionId,
    drawn: &Drawn,
    file: &FileDiff,
    busy: bool,
    cx: &Context<Panel>,
) -> Div {
    let theme = cx.theme();
    let mut left = layout::REVIEW_LINES;
    let mut body = v_flex()
        .w_full()
        .pb(space::S2)
        .font_family(theme.mono_font_family.clone())
        .type_code();
    let mut hidden = 0;
    let mut commented = false;
    let gutter = gutter(
        file.hunks
            .iter()
            .flat_map(|hunk| &hunk.lines)
            .map(|line| (line.old_line, line.new_line)),
    );
    for (index, hunk) in file.hunks.iter().enumerate() {
        if left == 0 {
            hidden += hunk.lines.len();
            continue;
        }
        let shown = hunk.lines.len().min(left);
        hidden += hunk.lines.len() - shown;
        left -= shown;
        commented |= hunk.lines[..shown]
            .iter()
            .any(|line| targeted(panel, session, &file.path, line));
        body = body.child(hunk_header(session, drawn, file, index, hunk, busy, cx));
        let rows = Shown {
            panel,
            session,
            file,
            hunk,
            gutter,
        };
        body = if panel.shows_split() {
            body.children(
                split_rows(&hunk.lines[..shown])
                    .into_iter()
                    .enumerate()
                    .map(|(at, (old, new))| rows.split_row(at, old, new, cx)),
            )
        } else {
            body.children(
                hunk.lines[..shown]
                    .iter()
                    .enumerate()
                    .map(|(at, line)| rows.unified_row(at, line, cx)),
            )
        };
    }
    body.when(hidden > 0, |body| {
        body.child(
            div()
                .px(space::S3)
                .pt(space::S1)
                .text_color(theme.muted_foreground)
                .child(SharedString::from(format!(
                    "{} more not shown",
                    counted(hidden, "line")
                ))),
        )
    })
    .when(!commented, |body| {
        body.children(left_behind(panel, session, &file.path, cx))
    })
}

fn hunk_header(
    session: SessionId,
    drawn: &Drawn,
    file: &FileDiff,
    index: usize,
    hunk: &Hunk,
    busy: bool,
    cx: &Context<Panel>,
) -> impl IntoElement {
    let theme = cx.theme();
    let reverted = drawn.clone();
    let whole_file = !matches!(file.kind, ChangeKind::Modified | ChangeKind::Renamed);
    h_flex()
        .h(size::ROW)
        .px(space::S3)
        .gap(space::S2)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(hunk.header())),
        )
        .child(
            div()
                .flex_none()
                .font_family(theme.font_family.clone())
                .child(
                    Button::new(ids::hunk_revert(&file.path, hunk.old_start))
                        .ghost()
                        .label("Revert")
                        .tooltip(if whole_file {
                            "Discard this file"
                        } else {
                            "Undo this change in the file"
                        })
                        .idle(cx, busy || file.binary)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            let Some(file) = reverted.file() else {
                                return;
                            };
                            if whole_file {
                                this.confirm_discard(session, file, window, cx);
                                return;
                            }
                            let action = GitAction::RevertHunk { file, hunk: index };
                            this.act(session, action, cx);
                        })),
                ),
        )
}
