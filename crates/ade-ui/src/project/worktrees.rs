use ade_core::ProjectId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, Stateful, TestSupportExt, Window, div};

use super::ProjectView;
use super::bases::bases;
use super::left_behind::taken_out;
use super::limits::picked;
use super::lost::{Lies, lost_variant};
use super::unfolded::whole;
use crate::choice::{Hang, Options, choice};
use crate::cockpit::{LeftBehind, ProjectSetup, SlotRow, Worktrees};
use crate::demo;
use crate::dialogs::{Question, Weight, ask};
use crate::fault::Notice;
use crate::folio::measure;
use crate::format::disk;
use crate::ids;
use crate::page::{self, Aside, Leaf};
use crate::session::along::named;
use crate::tokens::{Type, leaf as paper, press, size, space, width};
use crate::words::Words as _;

const LIMITS: [u8; 4] = [1, 2, 3, 4];

fn state_of(row: &SlotRow) -> String {
    match (row.slot.dirty, row.slot.ahead) {
        (true, _) => say::project::uncommitted_changes().to_owned(),
        (false, _) if row.slot.hides_edits => say::project::edits_git_does_not().to_owned(),
        (false, _) if !row.only_here.is_empty() => {
            say::project::files_only_here(row.only_here.files())
        }
        (false, 0) => say::project::nothing_to_merge().to_owned(),
        (false, ahead) => {
            let ahead = usize::try_from(ahead).unwrap_or(usize::MAX);
            let merge = say::project::commits_to_merge(ahead);
            match row.slot.published {
                true => say::project::and_pushed(merge),
                false => merge,
            }
        }
    }
}

fn slot_row(
    (view, window): (&ProjectView, &Window),
    project: ProjectId,
    base: Option<&str>,
    row: &SlotRow,
    cx: &Context<ProjectView>,
) -> Stateful<Div> {
    let index = row.slot.index;
    let mergeable = !row.slot.dirty && row.slot.ahead > 0;
    let title = say::project::merge_into(
        row.slot
            .branch
            .as_deref()
            .unwrap_or(say::project::this_worktree()),
        base.unwrap_or(say::project::base_branch()),
    );
    let cockpit = view.cockpit.read(cx);
    let holder = match row.slot.holder.as_deref() {
        None => say::project::free().to_owned(),
        Some(holder) => cockpit
            .holder_title(holder)
            .map_or_else(|| say::project::deleted_session().to_owned(), str::to_owned),
    };
    let own_base = cockpit.base_of_the_copy(&row.slot.path);
    let holder = match own_base.map(say::bases::base_of_the_copy) {
        Some(base) => format!("{holder}, {base}"),
        None => holder,
    };
    let branch = row
        .slot
        .branch
        .clone()
        .unwrap_or_else(|| say::project::no_branch().to_owned());
    let spoken = [&*branch, &*holder].join(", ");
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
    let lies = lost_variant(cockpit, row.slot.holder.as_deref());
    let state = lies.as_ref().map_or_else(|| state_of(row), Lies::told);
    let mergeable = mergeable && lies.is_none() && !demo::is_here(cx);
    let place = (project, index);
    let told = view.told_of_the_copy(place, row, window, cx);
    let head = h_flex()
        .w_full()
        .min_h(size::ROW_XL)
        .py(space::S1)
        .gap(space::S4)
        .child(view.opens_the_copy(place, (spoken, words), cx))
        .child(
            page::hint(state.clone(), cx)
                .min_w_0()
                .truncate()
                .test_text(state),
        )
        .children(lies.and_then(|lies| lies.answers(&view.cockpit, cx)))
        .when(mergeable, |line| {
            line.child(
                Button::new(ids::worktree_merge(index))
                    .label(say::project::merge())
                    .word(cx.theme().foreground, cx)
                    .mx(-space::S2)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm_slot_merge(project, index, title.clone(), window, cx);
                    })),
            )
        })
        .when(!row.only_here.is_empty(), |line| {
            let left = LeftBehind::from(row);
            line.child(
                Button::new(ids::worktree_remove(index))
                    .label(say::project::remove_dots())
                    .word(cx.theme().foreground, cx)
                    .mx(-space::S2)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.decide_about(project, vec![left.clone()], window, cx);
                    })),
            )
        })
        .when(!demo::is_here(cx), |line| {
            line.child(
                page::hint(size, cx)
                    .tabular()
                    .flex_none()
                    .w(width::FIGURE)
                    .text_right(),
            )
        });
    whole(row, head, told)
}

fn limit_row(
    project: ProjectId,
    limit: u8,
    base: Option<&str>,
    cx: &Context<ProjectView>,
) -> Stateful<Div> {
    let base = base.map(|base| Aside::told(say::project::new_branches_start(base)));
    page::setting(
        say::project::copies_to_keep,
        base.unwrap_or_default(),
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

fn files_that_go_along(
    project: ProjectId,
    known: &Worktrees,
    cx: &Context<ProjectView>,
) -> Option<Stateful<Div>> {
    if known.is_listed {
        return Some(page::quiet_row(
            ids::WORKTREES_ALONG,
            say::along::listed(),
            cx,
        ));
    }
    if known.stay.is_empty() {
        return None;
    }
    let names = known.stay.clone();
    let told = say::along::stay_in_the_project(named(&names));
    let bring = Button::new(ids::WORKTREES_BRING)
        .label(say::along::bring_them())
        .word(cx.theme().foreground, cx)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.cockpit.update(cx, |cockpit, cx| {
                cockpit.lists_what_goes_along(project, names.clone(), cx);
            });
        }));
    let row = page::entry(ids::WORKTREES_ALONG)
        .child(page::hint(told, cx).flex_1().min_w_0())
        .child(bring.flex_none().mr(-press::PAD));
    Some(row)
}

fn tidying(project: ProjectId, cx: &Context<ProjectView>) -> impl IntoElement {
    h_flex()
        .child(
            Button::new(ids::WORKTREES_TIDY)
                .label(say::project::remove_unused())
                .word(cx.theme().foreground, cx)
                .tooltip(say::project::deletes_free_merged_worktrees())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.remove_the_unused(project, window, cx);
                })),
        )
        .child(
            Button::new(ids::WORKTREES_REFRESH)
                .ghost()
                .icon(IconName::RotateCcw)
                .text_color(cx.theme().muted_foreground)
                .tooltip(say::project::refresh())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.cockpit.update(cx, |cockpit, cx| {
                        cockpit.review_worktrees(project, true, cx);
                        cockpit.looks_for_bases(project, cx);
                    });
                })),
        )
}

pub(super) fn worktrees_tab(
    (view, window): (&ProjectView, &Window),
    project: ProjectId,
    setup: &ProjectSetup,
    leaf: Leaf,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let cockpit = view.cockpit.read(cx);
    let known = cockpit.copies_to_show(project, cx);
    let problem = cockpit
        .slot_fault(project)
        .cloned()
        .map(|fault| Notice::on_a_page(ids::WORKTREE, fault, &view.cockpit, leaf));
    let frame = v_flex().id(ids::WORKTREES).w_full();
    if !known.repository {
        let none = page::quiet_row(ids::WORKTREES_NONE, say::project::not_git_repository(), cx);
        return frame
            .child(leaf.row(none).pt(paper::SECTION - measure::ROW))
            .test_support()
            .into_any_element();
    }
    let base = known.base.as_deref();
    let none = known
        .slots
        .is_empty()
        .then(|| page::quiet_row(ids::WORKTREES_NONE, say::project::no_worktrees_yet(), cx));
    let rows = known
        .slots
        .iter()
        .map(|row| slot_row((view, window), project, base, row, cx))
        .chain(none);
    let along = files_that_go_along(project, &known, cx);
    let along = along.map(|row| page::section(leaf, say::along::go_along(), [row], cx));
    let own_base = bases(view, project, setup, leaf, cx);
    let limit = limit_row(project, setup.config.worktrees.slots, base, cx);
    let may_tidy = !known.slots.is_empty() && !demo::is_here(cx);
    let tidy = may_tidy.then(|| page::tools(leaf, tidying(project, cx)));
    let above_the_list = match tidy {
        Some(_) => space::S2,
        None => paper::SECTION - measure::ROW,
    };
    frame
        .children(tidy)
        .children(problem)
        .child(leaf.row(page::listed(rows)).pt(above_the_list))
        .children(taken_out(&known.taken_out, leaf, cx))
        .children(along)
        .children(own_base)
        .child(leaf.row(page::listed([limit])).pt(paper::SECTION))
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
            note: say::window::in_project_folder_on().into(),
            answer: say::project::merge(),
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
