use ade_core::ProjectId;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, Stateful, TestSupportExt, Window, div};

use super::ProjectView;
use super::limits::picked;
use crate::choice::{Hang, Options, choice};
use crate::cockpit::{ProjectSetup, SlotRow};
use crate::dialogs::{Question, Weight, ask};
use crate::folio::measure;
use crate::format::{counted, disk};
use crate::ids;
use crate::page::{self, Leaf};
use crate::tokens::{Type, leaf as paper, space, width};
use crate::words::Words as _;

const INTRO: &str =
    "Copies of the repository, one branch each, so sessions do not get in each other's way.";
const NOT_A_REPOSITORY: &str =
    "This folder is not a git repository, so sessions run in the project folder.";
const NONE: &str = "None yet. Choose New worktree when you start a session.";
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
    let branch = row
        .slot
        .branch
        .clone()
        .unwrap_or_else(|| "no branch".to_owned());
    let words = v_flex()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .type_body()
                .truncate()
                .child(SharedString::from(branch)),
        )
        .child(page::hint(holder, cx).truncate());
    let size = row.bytes.map(disk).unwrap_or_default();
    page::entry(ids::worktree(index))
        .gap(space::S4)
        .child(words)
        .child(page::hint(state_of(row), cx).flex_none())
        .when(mergeable, |line| {
            line.child(
                Button::new(ids::worktree_merge(index))
                    .label("Merge")
                    .word(cx.theme().foreground, cx)
                    .mx(-space::S2)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm_slot_merge(project, index, title.clone(), window, cx);
                    })),
            )
        })
        .child(
            page::hint(size, cx)
                .tabular()
                .flex_none()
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
    page::setting(
        "Keep up to",
        hint,
        choice(
            ids::WORKTREES_LIMIT,
            Hang::End,
            Options::named(limit, &LIMITS, |count| count.to_string()),
            picked(cx, move |this, slots, cx| {
                this.set_slot_limit(project, slots, cx);
            }),
            cx,
        ),
        cx,
    )
}

fn tidying(project: ProjectId, cx: &Context<ProjectView>) -> impl IntoElement {
    h_flex()
        .child(
            Button::new(ids::WORKTREES_TIDY)
                .label("Remove unused")
                .word(cx.theme().foreground, cx)
                .tooltip("Deletes free worktrees that are clean and merged")
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.tidy_worktrees(project, cx));
                })),
        )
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
}

pub(super) fn worktrees_tab(
    view: &ProjectView,
    project: ProjectId,
    setup: &ProjectSetup,
    leaf: Leaf,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let cockpit = view.cockpit.read(cx);
    let known = cockpit.worktrees(project).cloned().unwrap_or_default();
    let danger = cx.theme().danger;
    let problem = cockpit
        .slot_problem(project)
        .map(|problem| page::remark(leaf, ids::WORKTREES_PROBLEM, problem.to_owned(), danger));
    let frame = v_flex().id(ids::WORKTREES).w_full();
    if !known.repository {
        let none = page::quiet_row(ids::WORKTREES_NONE, NOT_A_REPOSITORY, cx);
        return frame
            .child(leaf.row(None, none).pt(paper::SECTION - measure::ROW))
            .test_support()
            .into_any_element();
    }
    let base = known.base.as_deref();
    let none = known
        .slots
        .is_empty()
        .then(|| page::quiet_row(ids::WORKTREES_NONE, NONE, cx));
    let rows = known
        .slots
        .iter()
        .map(|row| slot_row(view, project, base, row, cx))
        .chain(none);
    let limit = limit_row(project, setup.config.worktrees.slots, base, cx);
    frame
        .child(page::preface(
            leaf,
            INTRO,
            tidying(project, cx).into_any_element(),
            cx,
        ))
        .children(problem)
        .child(page::section(leaf, "Worktrees", rows, cx))
        .child(page::section(leaf, "Limit", [limit], cx))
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
        let question = Question {
            title: title.into(),
            note: MERGE_NOTE.into(),
            answer: "Merge",
            weight: Weight::Usual,
        };
        let cockpit = self.cockpit.clone();
        ask(question, window, cx, move |_, cx| {
            cockpit.update(cx, |cockpit, cx| {
                cockpit.merge_worktree(project, index, cx);
            });
        });
    }
}
