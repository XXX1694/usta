use ade_core::{DiffStat, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Hsla, SharedString, TestSupportExt, div};

use crate::cockpit::{GitView, Review};
use crate::format::counted;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::{Type, size, space};
use crate::widgets::{Idle as _, diff_stat, dot, inline_icon};
use crate::words::Words as _;

const NO_REMOTE_BRANCH: &str = "Switch to a branch of your own to open a pull request";
const ON_BASE: &str = "This is the base branch: a pull request needs a branch of its own";
const PUSHES: &str = "Push this branch and open a pull request";
const NO_ORIGIN: &str = "This repository has no remote named origin to push to";
const NO_BASE: &str = "The base branch of this repository is not known";
const NO_REPOSITORY: &str = "Not a git repository, nothing to commit to";

fn frame(cx: &App) -> Div {
    v_flex()
        .flex_none()
        .px(space::S5)
        .bg(cx.theme().background)
        .border_t_1()
        .border_color(cx.theme().border)
}

fn quiet(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}

fn files(stat: DiffStat, viewed: usize) -> String {
    let count = stat.files as usize;
    match viewed {
        0 => counted(count, "file"),
        seen => format!("{seen} of {count} viewed"),
    }
}

fn summary(stat: DiffStat, viewed: usize, cx: &App) -> Div {
    h_flex()
        .h(size::SUBBAR)
        .gap(space::S3)
        .when(stat.files > 0, |row| {
            row.child(quiet(files(stat, viewed), cx).flex_none())
                .child(diff_stat(stat.added, stat.removed, true, cx))
        })
}

pub(super) fn without_git(stat: DiffStat, viewed: usize, known: bool, cx: &App) -> AnyElement {
    frame(cx)
        .child(
            summary(stat, viewed, cx)
                .child(div().flex_1())
                .when(known, |row| {
                    row.child(quiet(NO_REPOSITORY, cx).min_w_0().truncate())
                }),
        )
        .into_any_element()
}

fn standing(review: Review, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let tone: Hsla = match review {
        Review::Conflicts => theme.danger,
        Review::ReadyToMerge => theme.success,
        Review::Uncommitted | Review::Clean => theme.muted_foreground,
    };
    h_flex()
        .id(ids::CHANGES_REVIEW)
        .flex_none()
        .gap(space::S2)
        .type_meta()
        .child(dot(tone))
        .child(review.label())
        .test_support()
}

fn layout_button(split: bool, cx: &Context<Panel>) -> Button {
    let (icon, hint) = if split {
        (IconName::Rows2, "Show one column")
    } else {
        (IconName::Columns2, "Show old and new side by side")
    };
    Button::new(ids::CHANGES_VIEW)
        .ghost()
        .icon(icon)
        .text_color(cx.theme().muted_foreground)
        .tooltip(hint)
        .on_click(cx.listener(move |this, _, _, cx| this.set_split(!split, cx)))
}

fn branch(view: &GitView, cx: &App) -> impl IntoElement {
    h_flex()
        .id(ids::CHANGES_BRANCH)
        .flex_1()
        .min_w_0()
        .gap(space::S1)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(inline_icon(IconName::GitBranch).flex_none())
        .child(
            div()
                .min_w_0()
                .truncate()
                .child(SharedString::from(view.branch_label())),
        )
        .test_support()
}

fn open_pr_hint(view: &GitView) -> &'static str {
    match &view.snapshot.branch {
        None => NO_REMOTE_BRANCH,
        Some(_) if !view.remote => NO_ORIGIN,
        Some(_) if view.base.is_none() => NO_BASE,
        Some(_) if view.on_base() => ON_BASE,
        Some(_) => PUSHES,
    }
}

fn actions(
    panel: &Panel,
    session: &TaskSession,
    view: &GitView,
    busy: bool,
    cx: &Context<Panel>,
) -> impl IntoElement {
    let id = session.id;
    let ink = cx.theme().foreground;
    let written = !panel.review.message.read(cx).value().trim().is_empty();
    let branch = view.snapshot.branch.clone();
    let hint = open_pr_hint(view);
    let mergeable = panel.cockpit.read(cx).can_merge_slot(id);
    let base = view.base.clone().unwrap_or_default();
    let question = format!("Merge {} into {base}?", view.branch_label());
    h_flex()
        .flex_none()
        .gap(space::S1)
        .when(session.slot.is_some(), |row| {
            row.child(
                Button::new(ids::CHANGES_MERGE_SLOT)
                    .label("Merge")
                    .word(ink, cx)
                    .tooltip(format!("Merge this worktree into {base}"))
                    .idle(cx, busy || !mergeable)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm_merge(id, question.clone(), window, cx);
                    })),
            )
        })
        .child(
            Button::new(ids::CHANGES_OPEN_PR)
                .label("Open PR")
                .word(ink, cx)
                .tooltip(hint)
                .idle(cx, busy || hint != PUSHES)
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Some(branch) = branch.clone() {
                        this.confirm_open_pr(id, branch, window, cx);
                    }
                })),
        )
        .child(
            Button::new(ids::CHANGES_COMMIT)
                .label("Commit")
                .commit(busy || view.files.is_empty() || !written, cx)
                .on_click(cx.listener(move |this, _, _, cx| this.commit(id, cx))),
        )
}

pub(super) fn footer(
    panel: &Panel,
    session: &TaskSession,
    view: &GitView,
    busy: bool,
    cx: &Context<Panel>,
) -> impl IntoElement {
    let stat = view.stat();
    let shown = !view.files.is_empty();
    let ring = cx.theme().ring;
    frame(cx)
        .pb(space::S3)
        .child(
            h_flex()
                .gap(space::S3)
                .child(standing(view.review(), cx))
                .child(summary(stat, panel.viewed_files(), cx).flex_1().min_w_0())
                .when(shown && panel.can_split(cx), |row| {
                    row.mr(-space::S2)
                        .child(layout_button(panel.shows_split(), cx))
                }),
        )
        .child(
            div()
                .id(ids::CHANGES_MESSAGE)
                .w_full()
                .border_b_1()
                .border_color(cx.theme().input)
                .track_focus(&panel.review.field)
                .in_focus(move |line| line.border_color(ring))
                .child(
                    div().ml(-size::FIELD_INSET).child(
                        Input::new(&panel.review.message)
                            .appearance(false)
                            .type_body(),
                    ),
                )
                .test_support(),
        )
        .child(
            h_flex()
                .pt(space::S2)
                .gap(space::S3)
                .child(branch(view, cx))
                .child(actions(panel, session, view, busy, cx)),
        )
}
