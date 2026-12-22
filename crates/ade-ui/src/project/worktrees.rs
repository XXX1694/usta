use ade_core::ProjectId;
use gpui_kit::assets::IconName;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, Stateful, TestSupportExt, Window, div};

use super::ProjectView;
use super::limits::choice;
use crate::cockpit::{ProjectSetup, SlotRow};
use crate::dialogs::{Weight, question};
use crate::format::{counted, disk};
use crate::ids;
use crate::page;
use crate::tokens::{Type, size, space, width};
use crate::widgets::row_icon;

const INTRO: &str =
    "Copies of the repository, one branch each, so sessions do not get in each other's way";
const NOT_A_REPOSITORY: &str =
    "This folder is not a git repository, so sessions run in the project folder.";
const NONE: &str = "None yet. Choose New worktree when you start a session";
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
) -> Stateful<Div> {
    let theme = cx.theme();
    let index = row.slot.index;
    let mergeable = !row.slot.dirty && row.slot.ahead > 0;
    let title = format!(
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
    let meta = |text: String| {
        div()
            .flex_none()
            .type_meta()
            .text_color(theme.muted_foreground)
            .child(SharedString::from(text))
    };
    let branch = row
        .slot
        .branch
        .clone()
        .unwrap_or_else(|| "no branch".to_owned());
    h_flex()
        .id(ids::worktree(index))
        .w_full()
        .min_h(size::ROW_TWO)
        .px(space::CARD)
        .py(space::S1)
        .gap(space::S4)
        .child(
            row_icon(IconName::GitBranch)
                .flex_none()
                .text_color(theme.muted_foreground),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .type_body()
                        .truncate()
                        .child(SharedString::from(branch)),
                )
                .child(
                    div()
                        .type_caption()
                        .truncate()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(holder)),
                ),
        )
        .child(meta(state_of(row)))
        .when(mergeable, |line| {
            line.child(
                Button::new(ids::worktree_merge(index))
                    .outline()
                    .label("Merge")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm_slot_merge(project, index, title.clone(), window, cx);
                    })),
            )
        })
        .child(
            meta(row.bytes.map(disk).unwrap_or_default())
                .w(width::FIGURE)
                .text_right(),
        )
}

fn limit_row(
    project: ProjectId,
    limit: u8,
    base: Option<&str>,
    cx: &Context<ProjectView>,
) -> Stateful<Div> {
    let hint = match base {
        Some(base) => format!("How many copies to keep. New branches start from {base}"),
        None => "How many copies to keep".to_owned(),
    };
    let counts = LIMITS
        .iter()
        .map(|count| (*count, count.to_string()))
        .collect();
    page::setting(
        "Keep up to",
        hint,
        choice(
            ids::WORKTREES_LIMIT,
            limit.to_string(),
            counts,
            limit,
            cx,
            move |this, slots, cx| this.set_slot_limit(project, slots, cx),
        ),
        cx,
    )
}

fn tidying(project: ProjectId, cx: &Context<ProjectView>) -> impl IntoElement {
    h_flex()
        .gap(space::S2)
        .child(
            Button::new(ids::WORKTREES_REFRESH)
                .ghost()
                .icon(IconName::RotateCcw)
                .text_color(cx.theme().muted_foreground)
                .tooltip("Read the worktrees again")
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.cockpit.update(cx, |cockpit, cx| {
                        cockpit.review_worktrees(project, true, cx);
                    });
                })),
        )
        .child(
            Button::new(ids::WORKTREES_TIDY)
                .outline()
                .label("Remove unused")
                .tooltip("Deletes free worktrees that are clean and merged")
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.tidy_worktrees(project, cx));
                })),
        )
}

pub(super) fn worktrees_tab(
    view: &ProjectView,
    project: ProjectId,
    setup: &ProjectSetup,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let cockpit = view.cockpit.read(cx);
    let known = cockpit.worktrees(project).cloned().unwrap_or_default();
    let problem = cockpit.slot_problem(project).map(str::to_owned);
    let frame = v_flex().id(ids::WORKTREES).w_full().gap(space::S4);
    if !known.repository {
        let row = page::quiet_row(ids::WORKTREES_NONE, NOT_A_REPOSITORY, cx);
        return frame
            .child(page::block("Worktrees", [row], cx))
            .test_support()
            .into_any_element();
    }
    let base = known.base.as_deref();
    let none = known
        .slots
        .is_empty()
        .then(|| page::quiet_row(ids::WORKTREES_NONE, NONE, cx));
    let rows = [limit_row(project, setup.config.worktrees.slots, base, cx)]
        .into_iter()
        .chain(
            known
                .slots
                .iter()
                .map(|row| slot_row(view, project, base, row, cx)),
        )
        .chain(none);
    frame
        .children(problem.map(|problem| {
            div()
                .id(ids::WORKTREES_PROBLEM)
                .type_meta()
                .text_color(cx.theme().danger)
                .child(SharedString::from(problem))
                .test_support()
        }))
        .child(page::noted_block(
            "Worktrees",
            Some(INTRO.into()),
            Some(tidying(project, cx).into_any_element()),
            rows,
            cx,
        ))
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
        title: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.clone();
        window.open_alert_dialog(cx, move |alert, _, cx| {
            let cockpit = cockpit.clone();
            question(alert, title.clone(), MERGE_NOTE, "Merge", Weight::Usual, cx).on_ok(
                move |_, _, cx| {
                    cockpit.update(cx, |cockpit, cx| {
                        cockpit.merge_worktree(project, index, cx);
                    });
                    true
                },
            )
        });
    }
}
