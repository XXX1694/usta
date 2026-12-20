use ade_core::ProjectId;
use gpui_kit::assets::IconName;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, TestSupportExt, Window, div};

use super::ProjectView;
use super::limits::choice;
use crate::cockpit::{ProjectSetup, SlotRow};
use crate::format::{counted, disk};
use crate::ids;
use crate::tokens::{Type, size, space, width};
use crate::widgets::mono;

const INTRO: &str = "A session can run in its own copy of the repository, on its own branch. \
                     A finished, merged copy is reused and keeps its build caches.";
const NOT_A_REPOSITORY: &str =
    "This folder is not a git repository, so sessions run in the project folder.";
const NONE: &str = "No worktrees yet. Choose New worktree when you start a session.";
const LIMITS: [u8; 4] = [1, 2, 3, 4];
const MERGE_NOTE: &str =
    "The merge is made in the project folder. If files conflict, nothing is changed.";

fn state_of(row: &SlotRow) -> String {
    match (row.slot.dirty, row.slot.ahead) {
        (true, _) => "uncommitted changes".to_owned(),
        (false, 0) => "nothing to merge".to_owned(),
        (false, ahead) => format!(
            "{} to merge{}",
            counted(usize::try_from(ahead).unwrap_or(usize::MAX), "commit"),
            if row.slot.published { ", pushed" } else { "" }
        ),
    }
}

fn slot_row(
    view: &ProjectView,
    project: ProjectId,
    base: Option<&str>,
    row: &SlotRow,
    cx: &Context<ProjectView>,
) -> impl IntoElement {
    let theme = cx.theme();
    let index = row.slot.index;
    let mergeable = !row.slot.dirty && row.slot.ahead > 0;
    let question = format!(
        "Merge {} into {}?",
        row.slot.branch.as_deref().unwrap_or("this worktree"),
        base.unwrap_or("the base branch")
    );
    let cockpit = view.cockpit.read(cx);
    let holder = match row.slot.holder.as_deref() {
        None => "Free".to_owned(),
        Some(holder) => cockpit
            .holder_title(holder)
            .map_or_else(|| "A session that left Usta".to_owned(), str::to_owned),
    };
    h_flex()
        .id(ids::worktree(row.slot.index))
        .h(size::ROW_XL)
        .gap(space::S3)
        .border_t_1()
        .border_color(theme.border)
        .child(
            div()
                .flex_none()
                .w(width::INDEX)
                .text_color(theme.muted_foreground)
                .child(SharedString::from(row.slot.index.to_string())),
        )
        .child(
            mono(
                row.slot
                    .branch
                    .clone()
                    .unwrap_or_else(|| "no branch".to_owned()),
                cx,
            )
            .flex_none()
            .max_w(width::BRANCH)
            .truncate(),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(SharedString::from(holder)),
        )
        .child(
            div()
                .flex_none()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(state_of(row))),
        )
        .when(mergeable, |line| {
            line.child(
                Button::new(ids::worktree_merge(index))
                    .ghost()
                    .xsmall()
                    .label("Merge")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm_slot_merge(project, index, question.clone(), window, cx);
                    })),
            )
        })
        .child(
            div()
                .flex_none()
                .w(width::FIGURE)
                .text_right()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(row.bytes.map(disk).unwrap_or_default())),
        )
        .test_support()
}

pub(super) fn worktrees_tab(
    view: &ProjectView,
    project: ProjectId,
    setup: &ProjectSetup,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let theme = cx.theme();
    let cockpit = view.cockpit.read(cx);
    let known = cockpit.worktrees(project).cloned().unwrap_or_default();
    let problem = cockpit.slot_problem(project).map(str::to_owned);
    let limit = setup.config.worktrees.slots;
    let quiet = |text: &'static str| div().text_color(theme.muted_foreground).child(text);
    if !known.repository {
        return v_flex()
            .id(ids::WORKTREES)
            .w_full()
            .child(quiet(NOT_A_REPOSITORY))
            .test_support()
            .into_any_element();
    }
    let base = known
        .base
        .clone()
        .map(|base| format!("New branches start from {base}."))
        .unwrap_or_default();
    v_flex()
        .id(ids::WORKTREES)
        .w_full()
        .gap(space::S4)
        .child(quiet(INTRO))
        .child(
            h_flex()
                .gap(space::S2)
                .type_meta()
                .text_color(theme.muted_foreground)
                .child("Keep up to")
                .child(choice(
                    ids::WORKTREES_LIMIT,
                    limit.to_string(),
                    LIMITS
                        .iter()
                        .map(|count| (*count, count.to_string()))
                        .collect(),
                    limit,
                    cx,
                    move |this, slots, cx| this.set_slot_limit(project, slots, cx),
                ))
                .child(SharedString::from(format!(
                    "worktrees for this project. {base}"
                ))),
        )
        .children(problem.map(|problem| {
            div()
                .id(ids::WORKTREES_PROBLEM)
                .type_meta()
                .text_color(theme.danger)
                .child(SharedString::from(problem))
                .test_support()
        }))
        .child(if known.slots.is_empty() {
            quiet(NONE).into_any_element()
        } else {
            v_flex()
                .w_full()
                .border_b_1()
                .border_color(theme.border)
                .children(
                    known
                        .slots
                        .iter()
                        .map(|row| slot_row(view, project, known.base.as_deref(), row, cx)),
                )
                .into_any_element()
        })
        .child(
            h_flex()
                .gap(space::S2)
                .child(
                    Button::new(ids::WORKTREES_TIDY)
                        .outline()
                        .small()
                        .label("Remove unused")
                        .tooltip("Deletes free worktrees that are clean and merged")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.cockpit
                                .update(cx, |cockpit, cx| cockpit.tidy_worktrees(project, cx));
                        })),
                )
                .child(
                    Button::new(ids::WORKTREES_REFRESH)
                        .ghost()
                        .small()
                        .icon(IconName::RotateCcw)
                        .tooltip("Read the worktrees again")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.cockpit.update(cx, |cockpit, cx| {
                                cockpit.review_worktrees(project, true, cx);
                            });
                        })),
                ),
        )
        .test_support()
        .into_any_element()
}

impl ProjectView {
    pub fn set_slot_limit(&mut self, project: ProjectId, slots: u8, cx: &mut Context<Self>) {
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.save_slot_limit(project, slots, cx)
        });
    }

    fn confirm_slot_merge(
        &mut self,
        project: ProjectId,
        index: u8,
        question: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.clone();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let cockpit = cockpit.clone();
            alert
                .confirm()
                .title(question.clone())
                .description(MERGE_NOTE)
                .ok_text("Merge")
                .on_ok(move |_, _, cx| {
                    cockpit.update(cx, |cockpit, cx| {
                        cockpit.merge_worktree(project, index, cx);
                    });
                    true
                })
        });
    }
}
