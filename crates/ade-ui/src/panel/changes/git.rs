use crate::widgets::Idle as _;
use ade_core::{SessionId, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, TestSupportExt, div};

use super::comment::without_its_file;
use crate::cockpit::{GitNote, GitView, Review};
use crate::format::counted;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::{Type, size, space};
use crate::widgets::{diff_stat, dot, mono, quiet};

const CLEAN: &str = "No uncommitted changes.";
const NO_REMOTE_BRANCH: &str = "Switch to a branch of your own to open a pull request";
const ON_BASE: &str = "This is the base branch: a pull request needs a branch of its own";
const PUSHES: &str = "Push this branch and open a pull request";
const NO_ORIGIN: &str = "This repository has no remote named origin to push to";
const NO_BASE: &str = "The base branch of this repository is not known";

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
        quiet(CLEAN, cx).into_any_element()
    } else {
        super::file_rows(panel, cx)
    };
    v_flex()
        .size_full()
        .child(header(panel, view, cx))
        .children(note.map(|note| note_line(session.id, note, cx)))
        .child(div().flex_1().min_h_0().child(body))
        .children(without_its_file(panel, session.id, &view.files, cx))
        .child(footer(panel, session, view, busy, cx))
        .into_any_element()
}

fn header(panel: &Panel, view: &GitView, cx: &Context<Panel>) -> impl IntoElement {
    let theme = cx.theme();
    let stat = view.stat();
    let review = view.review();
    let split = panel.shows_split();
    let tone = match review {
        Review::Conflicts => theme.danger,
        Review::ReadyToMerge => theme.success,
        Review::Uncommitted | Review::Clean => theme.muted_foreground,
    };
    h_flex()
        .flex_none()
        .h(size::SUBBAR)
        .px(space::S3)
        .gap(space::S3)
        .when(!view.files.is_empty(), |row| {
            row.child(diff_stat(stat.added, stat.removed, true, cx))
                .child(
                    div()
                        .flex_none()
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(counted(view.files.len(), "file"))),
                )
        })
        .child(
            h_flex()
                .id(ids::CHANGES_REVIEW)
                .flex_none()
                .gap(space::S1)
                .type_meta()
                .child(dot(tone))
                .child(review.label())
                .test_support(),
        )
        .child(
            div()
                .id(ids::CHANGES_BRANCH)
                .flex_1()
                .min_w_0()
                .child(
                    mono(view.branch_label(), cx)
                        .truncate()
                        .text_color(theme.muted_foreground),
                )
                .test_support(),
        )
        .child(
            Button::new(ids::CHANGES_VIEW)
                .ghost()
                .icon(if split {
                    IconName::Rows2
                } else {
                    IconName::Columns2
                })
                .tooltip(if split {
                    "Show one column"
                } else {
                    "Show old and new side by side"
                })
                .on_click(cx.listener(move |this, _, _, cx| this.set_split(!split, cx))),
        )
}

fn note_line(session: SessionId, note: GitNote, cx: &Context<Panel>) -> impl IntoElement {
    let theme = cx.theme();
    let tone = if note.failed {
        theme.danger
    } else {
        theme.muted_foreground
    };
    h_flex()
        .id(ids::CHANGES_NOTE)
        .flex_none()
        .items_start()
        .px(space::S3)
        .py(space::S2)
        .gap(space::S2)
        .border_t_1()
        .border_color(theme.border)
        .type_meta()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_color(tone)
                .child(SharedString::from(note.text)),
        )
        .when(note.undo.is_some(), |row| {
            row.child(
                Button::new(ids::CHANGES_UNDO)
                    .outline()
                    .label("Undo")
                    .tooltip("Put the text back as it was")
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
                .tooltip("Dismiss")
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.dismiss_git_note(session, cx));
                })),
        )
        .test_support()
}

fn footer(
    panel: &Panel,
    session: &TaskSession,
    view: &GitView,
    busy: bool,
    cx: &Context<Panel>,
) -> impl IntoElement {
    let theme = cx.theme();
    let id = session.id;
    let written = !panel.review.message.read(cx).value().trim().is_empty();
    let branch = view.snapshot.branch.clone();
    let pr_hint = match &branch {
        None => NO_REMOTE_BRANCH,
        Some(_) if !view.remote => NO_ORIGIN,
        Some(_) if view.base.is_none() => NO_BASE,
        Some(_) if view.on_base() => ON_BASE,
        Some(_) => PUSHES,
    };
    let can_open = pr_hint == PUSHES && !busy;
    let merging = panel.cockpit.read(cx).can_merge_slot(id);
    let base = view.base.clone().unwrap_or_default();
    let merge_title = format!("Merge {} into {base}?", view.branch_label());
    let merge = Button::new(ids::CHANGES_MERGE_SLOT)
        .outline()
        .label("Merge")
        .tooltip(format!("Merge this worktree into {base}"))
        .idle(cx, busy || !merging)
        .on_click(cx.listener(move |this, _, window, cx| {
            this.confirm_merge(id, merge_title.clone(), window, cx);
        }));
    let open_pr = Button::new(ids::CHANGES_OPEN_PR)
        .outline()
        .label("Open PR")
        .tooltip(pr_hint)
        .idle(cx, !can_open)
        .on_click(cx.listener(move |this, _, window, cx| {
            if let Some(branch) = branch.clone() {
                this.confirm_open_pr(id, branch, window, cx);
            }
        }));
    let commit = Button::new(ids::CHANGES_COMMIT)
        .primary()
        .label("Commit")
        .idle_solid(cx, busy || view.files.is_empty() || !written)
        .on_click(cx.listener(move |this, _, _, cx| this.commit(id, cx)));
    v_flex()
        .flex_none()
        .px(space::S3)
        .py(space::S2)
        .gap(space::S2)
        .border_t_1()
        .border_color(theme.border)
        .child(
            div()
                .id(ids::CHANGES_MESSAGE)
                .w_full()
                .child(Input::new(&panel.review.message))
                .test_support(),
        )
        .child(
            h_flex()
                .justify_end()
                .gap(space::S2)
                .when(session.slot.is_some(), |row| row.child(merge))
                .child(open_pr)
                .child(commit),
        )
}
