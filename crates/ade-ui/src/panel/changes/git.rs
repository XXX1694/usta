use ade_core::{SessionId, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, SharedString, TestSupportExt, div};

use super::comment::without_its_file;
use super::footer::footer;
use crate::cockpit::{GitNote, GitView};
use crate::format::{counted, home_path};
use crate::ids;
use crate::panel::Panel;
use crate::tokens::{Type, space};
use crate::widgets::empty_state;
use crate::words::Words as _;

const CLEAN: &str = "No uncommitted changes";

pub(super) fn review(
    panel: &Panel,
    session: &TaskSession,
    view: &GitView,
    cx: &Context<Panel>,
) -> AnyElement {
    let cockpit = panel.cockpit.read(cx);
    let busy = cockpit.git_busy(session.id);
    let note = cockpit.git_note(session.id).cloned();
    let body = if view.files.is_empty() {
        clean(view, cx).into_any_element()
    } else {
        super::file_rows(panel, cx)
    };
    v_flex()
        .size_full()
        .child(div().flex_1().min_h_0().child(body))
        .children(without_its_file(panel, session.id, &view.files, cx))
        .children(note.map(|note| note_line(session.id, note, cx)))
        .child(footer(panel, session, view, busy, cx))
        .into_any_element()
}

fn clean(view: &GitView, cx: &App) -> Div {
    let said = match (&view.base, view.unmerged) {
        (Some(base), commits @ 1..) => {
            format!(
                "{} to merge into {base}",
                counted(commits as usize, "commit")
            )
        }
        _ => CLEAN.to_owned(),
    };
    empty_state(said, None, cx)
}

fn note_line(session: SessionId, note: GitNote, cx: &Context<Panel>) -> impl IntoElement {
    let theme = cx.theme();
    let tone = if note.failed {
        theme.danger
    } else {
        theme.muted_foreground
    };
    let kept = note
        .undo
        .as_ref()
        .map(|reverted| SharedString::from(format!("Kept in {}", home_path(&reverted.backup))));
    h_flex()
        .id(ids::CHANGES_NOTE)
        .flex_none()
        .items_start()
        .pl(space::S5)
        .pr(space::S3)
        .py(space::S2)
        .gap(space::S2)
        .border_t_1()
        .border_color(theme.border)
        .type_meta()
        .child(
            div()
                .id(ids::CHANGES_NOTE_TEXT)
                .flex_1()
                .min_w_0()
                .py(space::S1)
                .text_color(tone)
                .child(SharedString::from(note.text))
                .when_some(kept, |text, kept| {
                    text.tooltip(move |window, cx| Tooltip::new(kept.clone()).build(window, cx))
                }),
        )
        .when(note.undo.is_some(), |row| {
            row.child(
                Button::new(ids::CHANGES_UNDO)
                    .label("Undo")
                    .word(theme.foreground, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.cockpit
                            .update(cx, |cockpit, cx| cockpit.undo_revert(session, cx));
                    })),
            )
        })
        .child(
            Button::new(ids::CHANGES_NOTE_CLOSE)
                .ghost()
                .icon(IconName::X)
                .text_color(theme.muted_foreground)
                .tooltip("Dismiss")
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.dismiss_git_note(session, cx));
                })),
        )
        .test_support()
}
